use application::compartilhado::{ErroRepositorio, RequisicaoPagina, ResultadoPaginado};
use application::notas::leitura::DetalhesNota;
use application::notas::portas::RepositorioNotas;
use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::notas::{Nota, NotaId};
use sqlx::PgPool;

use super::erro::converter_erro;
use super::repositorio_roadmaps_postgres::concluir_chave;

pub struct RepositorioNotasPostgres {
    pool: PgPool,
}

impl RepositorioNotasPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RepositorioNotas for RepositorioNotasPostgres {
    async fn salvar(&self, nota: &Nota, chave: ChaveIdempotencia) -> Result<(), ErroRepositorio> {
        let mut transacao = self.pool.begin().await.map_err(converter_erro)?;
        sqlx::query!(
            "INSERT INTO notes (id, user_id, roadmap_id, content, note_date, created_at, updated_at)
             VALUES (
                $1, $2, (SELECT id FROM roadmaps WHERE user_id = $2 AND status = 'active'),
                $3, $4, $5, $5
             )",
            nota.id().para_uuid(),
            nota.usuario_id().para_uuid(),
            nota.conteudo(),
            nota.data(),
            nota.criada_em(),
        )
        .execute(&mut *transacao)
        .await
        .map_err(converter_erro)?;
        concluir_chave(&mut transacao, nota.usuario_id(), nota.id().para_uuid(), chave).await?;
        transacao.commit().await.map_err(converter_erro)
    }

    async fn listar(
        &self,
        usuario_id: UsuarioId,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<DetalhesNota>, ErroRepositorio> {
        let total = sqlx::query_scalar!(
            r#"SELECT count(*) AS "total!" FROM notes WHERE user_id = $1"#,
            usuario_id.para_uuid(),
        )
        .fetch_one(&self.pool)
        .await
        .map_err(converter_erro)?;

        let itens = sqlx::query_as!(
            DetalhesNota,
            "SELECT id, content AS conteudo, note_date AS data, created_at AS criada_em,
                updated_at AS atualizada_em
             FROM notes
             WHERE user_id = $1
             ORDER BY note_date DESC, id DESC
             LIMIT $2 OFFSET $3",
            usuario_id.para_uuid(),
            i64::from(pagina.tamanho()),
            pagina.deslocamento(),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)?;

        Ok(ResultadoPaginado {
            itens,
            requisicao: pagina,
            total_de_itens: total.unsigned_abs(),
        })
    }

    async fn buscar(
        &self,
        usuario_id: UsuarioId,
        nota_id: NotaId,
    ) -> Result<Option<DetalhesNota>, ErroRepositorio> {
        sqlx::query_as!(
            DetalhesNota,
            "SELECT id, content AS conteudo, note_date AS data, created_at AS criada_em,
                updated_at AS atualizada_em
             FROM notes
             WHERE id = $1 AND user_id = $2",
            nota_id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(converter_erro)
    }
}
