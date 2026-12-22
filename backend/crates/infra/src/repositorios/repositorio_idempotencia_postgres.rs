use application::compartilhado::{
    ErroRepositorio, LIMITE_DO_PROCESSAMENTO, RepositorioIdempotencia, RequisicaoIdempotente, Reserva,
    VALIDADE_DA_CHAVE,
};
use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use sqlx::PgPool;
use time::OffsetDateTime;

use super::erro::converter_erro;

#[derive(Clone)]
pub struct RepositorioIdempotenciaPostgres {
    pool: PgPool,
}

impl RepositorioIdempotenciaPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn apagar_vencidas(
        &self,
        usuario_id: UsuarioId,
        agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio> {
        sqlx::query!(
            "DELETE FROM idempotency_keys WHERE user_id = $1 AND expires_at <= $2",
            usuario_id.para_uuid(),
            agora,
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(())
    }

    /// Um só comando, para duas requisições ao mesmo tempo não ficarem ambas com a chave.
    async fn tomar_chave(
        &self,
        requisicao: &RequisicaoIdempotente,
        agora: OffsetDateTime,
    ) -> Result<bool, ErroRepositorio> {
        let resultado = sqlx::query!(
            "INSERT INTO idempotency_keys AS atual
                (user_id, key, request_method, request_path, request_hash, created_at, expires_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (user_id, key) DO UPDATE
                SET created_at = EXCLUDED.created_at, expires_at = EXCLUDED.expires_at
                WHERE atual.status = 'processing'
                    AND atual.created_at <= $8
                    AND atual.request_method = EXCLUDED.request_method
                    AND atual.request_path = EXCLUDED.request_path
                    AND atual.request_hash = EXCLUDED.request_hash",
            requisicao.usuario_id.para_uuid(),
            requisicao.chave.para_uuid(),
            requisicao.metodo,
            requisicao.caminho,
            requisicao.hash_do_corpo,
            agora,
            agora + VALIDADE_DA_CHAVE,
            agora - LIMITE_DO_PROCESSAMENTO,
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(resultado.rows_affected() == 1)
    }

    async fn descrever_existente(
        &self,
        requisicao: &RequisicaoIdempotente,
    ) -> Result<Reserva, ErroRepositorio> {
        let linha = sqlx::query!(
            "SELECT request_method, request_path, request_hash, response_body
             FROM idempotency_keys
             WHERE user_id = $1 AND key = $2",
            requisicao.usuario_id.para_uuid(),
            requisicao.chave.para_uuid(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(converter_erro)?;

        // Liberada entre um comando e outro: a pessoa repete e consegue.
        let Some(linha) = linha else {
            return Ok(Reserva::EmAndamento);
        };
        let mesma_requisicao = linha.request_method == requisicao.metodo
            && linha.request_path == requisicao.caminho
            && linha.request_hash == requisicao.hash_do_corpo;
        if !mesma_requisicao {
            return Ok(Reserva::RequisicaoDiferente);
        }
        match linha.response_body {
            Some(resposta) => Ok(Reserva::Concluida { resposta }),
            None => Ok(Reserva::EmAndamento),
        }
    }
}

#[async_trait]
impl RepositorioIdempotencia for RepositorioIdempotenciaPostgres {
    async fn reservar(
        &self,
        requisicao: &RequisicaoIdempotente,
        agora: OffsetDateTime,
    ) -> Result<Reserva, ErroRepositorio> {
        self.apagar_vencidas(requisicao.usuario_id, agora).await?;
        if self.tomar_chave(requisicao, agora).await? {
            return Ok(Reserva::Nova);
        }
        self.descrever_existente(requisicao).await
    }

    async fn liberar(&self, usuario_id: UsuarioId, chave: ChaveIdempotencia) -> Result<(), ErroRepositorio> {
        sqlx::query!(
            "DELETE FROM idempotency_keys WHERE user_id = $1 AND key = $2 AND status = 'processing'",
            usuario_id.para_uuid(),
            chave.para_uuid(),
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(())
    }

    fn liberar_em_segundo_plano(&self, usuario_id: UsuarioId, chave: ChaveIdempotencia) {
        let repositorio = self.clone();
        tokio::spawn(async move {
            if let Err(erro) = repositorio.liberar(usuario_id, chave).await {
                tracing::warn!(%erro, "chave de idempotência não liberada");
            }
        });
    }
}
