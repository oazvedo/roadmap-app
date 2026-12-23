use application::compartilhado::{ErroRepositorio, RequisicaoPagina, ResultadoPaginado};
use application::notas::leitura::{DetalhesNota, TarefaDaNota};
use application::notas::portas::{ErroAoSalvarNota, RepositorioNotas};
use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::notas::{Nota, NotaId};
use domain::roadmaps::TarefaId;
use sqlx::PgPool;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::erro::converter_erro;
use super::repositorio_roadmaps_postgres::{Transacao, concluir_chave};

pub struct RepositorioNotasPostgres {
    pool: PgPool,
}

impl RepositorioNotasPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

struct LinhaNota {
    id: Uuid,
    conteudo: String,
    data: Date,
    criada_em: OffsetDateTime,
    atualizada_em: OffsetDateTime,
}

#[async_trait]
impl RepositorioNotas for RepositorioNotasPostgres {
    async fn salvar(&self, nota: &Nota, chave: ChaveIdempotencia) -> Result<(), ErroAoSalvarNota> {
        let mut transacao = self.pool.begin().await.map_err(converter_erro)?;
        inserir_nota(&mut transacao, nota).await?;
        ligar_tarefas(&mut transacao, nota).await?;
        concluir_chave(&mut transacao, nota.usuario_id(), nota.id().para_uuid(), chave).await?;
        transacao.commit().await.map_err(converter_erro)?;
        Ok(())
    }

    async fn atualizar(&self, nota: &Nota) -> Result<(), ErroAoSalvarNota> {
        let mut transacao = self.pool.begin().await.map_err(converter_erro)?;
        atualizar_nota(&mut transacao, nota).await?;
        sqlx::query!("DELETE FROM note_tasks WHERE note_id = $1", nota.id().para_uuid())
            .execute(&mut *transacao)
            .await
            .map_err(converter_erro)?;
        ligar_tarefas(&mut transacao, nota).await?;
        transacao.commit().await.map_err(converter_erro)?;
        Ok(())
    }

    async fn excluir(&self, usuario_id: UsuarioId, nota_id: NotaId) -> Result<bool, ErroRepositorio> {
        let resultado = sqlx::query!(
            "DELETE FROM notes WHERE id = $1 AND user_id = $2",
            nota_id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(resultado.rows_affected() > 0)
    }

    async fn nota_e_de_outra_pessoa(
        &self,
        usuario_id: UsuarioId,
        nota_id: NotaId,
    ) -> Result<bool, ErroRepositorio> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM notes WHERE id = $1 AND user_id <> $2) AS "existe!""#,
            nota_id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .fetch_one(&self.pool)
        .await
        .map_err(converter_erro)
    }

    async fn listar(
        &self,
        usuario_id: UsuarioId,
        tarefa_id: Option<TarefaId>,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<DetalhesNota>, ErroRepositorio> {
        let tarefa_id = tarefa_id.map(TarefaId::para_uuid);
        let total = sqlx::query_scalar!(
            r#"SELECT count(*) AS "total!" FROM notes
             WHERE user_id = $1 AND ($2::uuid IS NULL
                OR EXISTS (SELECT 1 FROM note_tasks WHERE note_id = notes.id AND task_id = $2))"#,
            usuario_id.para_uuid(),
            tarefa_id,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(converter_erro)?;

        let linhas = sqlx::query_as!(
            LinhaNota,
            "SELECT id, content AS conteudo, note_date AS data, created_at AS criada_em,
                updated_at AS atualizada_em
             FROM notes
             WHERE user_id = $1 AND ($2::uuid IS NULL
                OR EXISTS (SELECT 1 FROM note_tasks WHERE note_id = notes.id AND task_id = $2))
             ORDER BY note_date DESC, created_at DESC, id DESC
             LIMIT $3 OFFSET $4",
            usuario_id.para_uuid(),
            tarefa_id,
            i64::from(pagina.tamanho()),
            pagina.deslocamento(),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)?;

        Ok(ResultadoPaginado {
            itens: self.completar_com_tarefas(usuario_id, linhas).await?,
            requisicao: pagina,
            total_de_itens: total.unsigned_abs(),
        })
    }

    async fn tarefa_e_do_usuario(
        &self,
        usuario_id: UsuarioId,
        tarefa_id: TarefaId,
    ) -> Result<bool, ErroRepositorio> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS (
                SELECT 1 FROM tasks t
                JOIN phases p ON p.id = t.phase_id
                JOIN roadmaps r ON r.id = p.roadmap_id
                WHERE t.id = $1 AND r.user_id = $2
             ) AS "existe!""#,
            tarefa_id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .fetch_one(&self.pool)
        .await
        .map_err(converter_erro)
    }

    async fn buscar(
        &self,
        usuario_id: UsuarioId,
        nota_id: NotaId,
    ) -> Result<Option<DetalhesNota>, ErroRepositorio> {
        let linha = sqlx::query_as!(
            LinhaNota,
            "SELECT id, content AS conteudo, note_date AS data, created_at AS criada_em,
                updated_at AS atualizada_em
             FROM notes
             WHERE id = $1 AND user_id = $2",
            nota_id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(converter_erro)?;
        let Some(linha) = linha else {
            return Ok(None);
        };

        let mut notas = self.completar_com_tarefas(usuario_id, vec![linha]).await?;
        Ok(notas.pop())
    }
}

impl RepositorioNotasPostgres {
    async fn completar_com_tarefas(
        &self,
        usuario_id: UsuarioId,
        linhas: Vec<LinhaNota>,
    ) -> Result<Vec<DetalhesNota>, ErroRepositorio> {
        let mut notas = Vec::new();
        let mut ids = Vec::new();
        for linha in linhas {
            ids.push(linha.id);
            notas.push(DetalhesNota {
                id: linha.id,
                conteudo: linha.conteudo,
                data: linha.data,
                criada_em: linha.criada_em,
                atualizada_em: linha.atualizada_em,
                tarefas: Vec::new(),
            });
        }

        let vinculos = sqlx::query!(
            "SELECT nt.note_id, t.id, t.title
             FROM note_tasks nt
             JOIN tasks t ON t.id = nt.task_id
             JOIN phases p ON p.id = t.phase_id
             JOIN roadmaps r ON r.id = p.roadmap_id
             WHERE nt.note_id = ANY($1) AND r.user_id = $2
             ORDER BY r.created_at, p.order_index, t.order_index, t.id",
            &ids,
            usuario_id.para_uuid(),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)?;

        for vinculo in vinculos {
            for nota in &mut notas {
                if nota.id == vinculo.note_id {
                    nota.tarefas.push(TarefaDaNota {
                        id: vinculo.id,
                        titulo: vinculo.title.clone(),
                    });
                }
            }
        }
        Ok(notas)
    }
}

/// O roadmap é o das tarefas ligadas (o ativo, se houver de mais de um); sem tarefa, o ativo.
async fn inserir_nota(transacao: &mut Transacao<'_>, nota: &Nota) -> Result<(), ErroRepositorio> {
    sqlx::query!(
        "INSERT INTO notes (id, user_id, roadmap_id, content, note_date, created_at, updated_at)
         VALUES (
            $1, $2,
            COALESCE(
                (SELECT r.id FROM tasks t
                 JOIN phases p ON p.id = t.phase_id
                 JOIN roadmaps r ON r.id = p.roadmap_id
                 WHERE t.id = ANY($6) AND r.user_id = $2
                 ORDER BY (r.status = 'active') DESC, r.created_at DESC, r.id
                 LIMIT 1),
                (SELECT id FROM roadmaps WHERE user_id = $2 AND status = 'active')
            ),
            $3, $4, $5, $5
         )",
        nota.id().para_uuid(),
        nota.usuario_id().para_uuid(),
        nota.conteudo(),
        nota.data(),
        nota.criada_em(),
        &ids_das_tarefas(nota),
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    Ok(())
}

/// Sem tarefa ligada, a nota fica no roadmap em que estava.
async fn atualizar_nota(transacao: &mut Transacao<'_>, nota: &Nota) -> Result<(), ErroAoSalvarNota> {
    let resultado = sqlx::query!(
        "UPDATE notes SET content = $3, note_date = $4, updated_at = $5,
            roadmap_id = COALESCE(
                (SELECT r.id FROM tasks t
                 JOIN phases p ON p.id = t.phase_id
                 JOIN roadmaps r ON r.id = p.roadmap_id
                 WHERE t.id = ANY($6) AND r.user_id = $2
                 ORDER BY (r.status = 'active') DESC, r.created_at DESC, r.id
                 LIMIT 1),
                roadmap_id
            )
         WHERE id = $1 AND user_id = $2",
        nota.id().para_uuid(),
        nota.usuario_id().para_uuid(),
        nota.conteudo(),
        nota.data(),
        nota.atualizada_em(),
        &ids_das_tarefas(nota),
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    if resultado.rows_affected() == 0 {
        return Err(ErroAoSalvarNota::NotaNaoEncontrada);
    }
    Ok(())
}

async fn ligar_tarefas(transacao: &mut Transacao<'_>, nota: &Nota) -> Result<(), ErroAoSalvarNota> {
    let ids = ids_das_tarefas(nota);
    // O FOR KEY SHARE impede que a tarefa seja excluída antes de o vínculo ser gravado.
    let resultado = sqlx::query!(
        "INSERT INTO note_tasks (note_id, task_id)
         SELECT $1, t.id FROM tasks t
         JOIN phases p ON p.id = t.phase_id
         JOIN roadmaps r ON r.id = p.roadmap_id
         WHERE t.id = ANY($3) AND r.user_id = $2
         FOR KEY SHARE OF t",
        nota.id().para_uuid(),
        nota.usuario_id().para_uuid(),
        &ids,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    if resultado.rows_affected() != ids.len() as u64 {
        return Err(ErroAoSalvarNota::TarefaNaoEncontrada);
    }
    Ok(())
}

fn ids_das_tarefas(nota: &Nota) -> Vec<Uuid> {
    let mut ids = Vec::new();
    for tarefa in nota.tarefas() {
        ids.push(tarefa.para_uuid());
    }
    ids
}
