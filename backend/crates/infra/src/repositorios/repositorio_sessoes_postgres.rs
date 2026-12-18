use application::autenticacao::portas::RepositorioSessoes;
use application::compartilhado::ErroRepositorio;
use async_trait::async_trait;
use domain::compartilhado::{SessaoId, UsuarioId};
use domain::sessoes::{HashTokenSessao, Sessao};
use sqlx::PgPool;
use time::OffsetDateTime;

use super::erro::converter_erro;

pub struct RepositorioSessoesPostgres {
    pool: PgPool,
}

impl RepositorioSessoesPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RepositorioSessoes for RepositorioSessoesPostgres {
    async fn salvar(&self, sessao: &Sessao) -> Result<(), ErroRepositorio> {
        let hash_token = sessao.hash_token();
        sqlx::query!(
            "INSERT INTO sessions (id, user_id, token_hash, created_at, expires_at)
             VALUES ($1, $2, $3, $4, $5)",
            sessao.id().para_uuid(),
            sessao.usuario_id().para_uuid(),
            hash_token.como_bytes().as_slice(),
            sessao.criada_em(),
            sessao.expira_em(),
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(())
    }

    async fn buscar_por_hash(&self, hash: HashTokenSessao) -> Result<Option<Sessao>, ErroRepositorio> {
        let linha = sqlx::query!(
            "SELECT id, user_id, created_at, expires_at FROM sessions WHERE token_hash = $1",
            hash.como_bytes().as_slice(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(converter_erro)?;

        let Some(linha) = linha else {
            return Ok(None);
        };
        Ok(Some(Sessao::restaurar(
            SessaoId::from(linha.id),
            UsuarioId::from(linha.user_id),
            hash,
            linha.created_at,
            linha.expires_at,
        )))
    }

    async fn atualizar_validade(&self, sessao: &Sessao) -> Result<(), ErroRepositorio> {
        sqlx::query!(
            "UPDATE sessions SET expires_at = $1 WHERE id = $2 AND user_id = $3",
            sessao.expira_em(),
            sessao.id().para_uuid(),
            sessao.usuario_id().para_uuid(),
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(())
    }

    async fn apagar(&self, id: SessaoId, usuario_id: UsuarioId) -> Result<(), ErroRepositorio> {
        sqlx::query!(
            "DELETE FROM sessions WHERE id = $1 AND user_id = $2",
            id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(())
    }

    async fn apagar_vencidas(
        &self,
        usuario_id: UsuarioId,
        agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio> {
        sqlx::query!(
            "DELETE FROM sessions WHERE user_id = $1 AND expires_at <= $2",
            usuario_id.para_uuid(),
            agora,
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(())
    }
}
