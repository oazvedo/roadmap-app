use application::bloqueios::portas::{AdicaoDeTarefa, RemocaoDeTarefa, RepositorioTarefasDeConselho};
use application::compartilhado::ErroRepositorio;
use application::roadmaps::leitura::DetalhesTarefa;
use async_trait::async_trait;
use domain::bloqueios::BloqueioId;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::roadmaps::{StatusTarefa, TarefaDeConselho, TarefaId, cabe_mais_uma_tarefa, pode_desfazer};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use super::erro::converter_erro;
use super::repositorio_roadmaps_postgres::{Transacao, concluir_chave};

pub struct RepositorioTarefasDeConselhoPostgres {
    pool: PgPool,
}

impl RepositorioTarefasDeConselhoPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RepositorioTarefasDeConselho for RepositorioTarefasDeConselhoPostgres {
    async fn adicionar(
        &self,
        (usuario_id, bloqueio_id): (UsuarioId, BloqueioId),
        tarefa: &TarefaDeConselho,
        chave: ChaveIdempotencia,
        agora: OffsetDateTime,
    ) -> Result<AdicaoDeTarefa, ErroRepositorio> {
        let mut transacao = self.pool.begin().await.map_err(converter_erro)?;
        // O bloqueio do roadmap vem antes de tudo: serializa com outra adição e com as edições.
        let roadmap_id = sqlx::query_scalar!(
            "SELECT id FROM roadmaps WHERE user_id = $1 AND status = 'active' FOR UPDATE",
            usuario_id.para_uuid(),
        )
        .fetch_optional(&mut *transacao)
        .await
        .map_err(converter_erro)?;

        let existente = sqlx::query_scalar!(
            "SELECT id FROM tasks WHERE origin_id = $1 AND origin_text = $2",
            bloqueio_id.para_uuid(),
            tarefa.texto_de_origem,
        )
        .fetch_optional(&mut *transacao)
        .await
        .map_err(converter_erro)?;

        let id = match existente {
            Some(id) => id,
            None => {
                let Some(roadmap_id) = roadmap_id else {
                    return Ok(AdicaoDeTarefa::SemFaseAtual);
                };
                let Some(fase_id) = buscar_fase_atual(&mut transacao, roadmap_id).await? else {
                    return Ok(AdicaoDeTarefa::SemFaseAtual);
                };
                let origem = (bloqueio_id, tarefa);
                match inserir_no_fim(&mut transacao, fase_id, origem, agora).await? {
                    Some(id) => id,
                    None => return Ok(AdicaoDeTarefa::FaseCheia),
                }
            }
        };

        concluir_chave(&mut transacao, usuario_id, id, chave).await?;
        transacao.commit().await.map_err(converter_erro)?;
        Ok(AdicaoDeTarefa::Adicionada(id))
    }

    async fn buscar(
        &self,
        usuario_id: UsuarioId,
        tarefa_id: TarefaId,
    ) -> Result<Option<DetalhesTarefa>, ErroRepositorio> {
        sqlx::query_as!(
            DetalhesTarefa,
            "SELECT t.id, t.title AS titulo, t.type AS tipo, t.is_required AS obrigatoria, t.status,
                NULLIF(t.origin, 'roadmap') AS origem
             FROM tasks t
             JOIN phases p ON p.id = t.phase_id
             JOIN roadmaps r ON r.id = p.roadmap_id
             WHERE t.id = $1 AND r.user_id = $2",
            tarefa_id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(converter_erro)
    }

    async fn remover(
        &self,
        (usuario_id, bloqueio_id): (UsuarioId, BloqueioId),
        tarefa_id: TarefaId,
        agora: OffsetDateTime,
    ) -> Result<RemocaoDeTarefa, ErroRepositorio> {
        let mut transacao = self.pool.begin().await.map_err(converter_erro)?;
        // Travar a tarefa impede que uma nota seja ligada a ela antes da exclusão.
        let tarefa = sqlx::query!(
            "SELECT t.status, t.phase_id
             FROM tasks t
             JOIN phases p ON p.id = t.phase_id
             JOIN roadmaps r ON r.id = p.roadmap_id
             WHERE t.id = $1 AND t.origin = 'blocker' AND t.origin_id = $2 AND r.user_id = $3
             FOR UPDATE OF r, t",
            tarefa_id.para_uuid(),
            bloqueio_id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .fetch_optional(&mut *transacao)
        .await
        .map_err(converter_erro)?;
        let Some(tarefa) = tarefa else {
            return Ok(RemocaoDeTarefa::Inexistente);
        };

        let tem_notas = sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM note_tasks WHERE task_id = $1) AS "existe!""#,
            tarefa_id.para_uuid(),
        )
        .fetch_one(&mut *transacao)
        .await
        .map_err(converter_erro)?;
        let Some(status) = StatusTarefa::de_texto(&tarefa.status) else {
            return Err(ErroRepositorio::Falha(
                "status de tarefa desconhecido".to_string(),
            ));
        };
        if !pode_desfazer(status, tem_notas) {
            return Ok(RemocaoDeTarefa::EmUso);
        }

        sqlx::query!("DELETE FROM tasks WHERE id = $1", tarefa_id.para_uuid())
            .execute(&mut *transacao)
            .await
            .map_err(converter_erro)?;
        marcar_fase_alterada(&mut transacao, tarefa.phase_id, agora).await?;
        transacao.commit().await.map_err(converter_erro)?;
        Ok(RemocaoDeTarefa::Removida)
    }
}

/// A primeira fase não concluída, e só se já foi aceita (RF-04).
async fn buscar_fase_atual(
    transacao: &mut Transacao<'_>,
    roadmap_id: Uuid,
) -> Result<Option<Uuid>, ErroRepositorio> {
    let fase = sqlx::query!(
        "SELECT id, status FROM phases
         WHERE roadmap_id = $1 AND status <> 'completed'
         ORDER BY order_index
         LIMIT 1",
        roadmap_id,
    )
    .fetch_optional(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    Ok(fase
        .filter(|fase| matches!(fase.status.as_str(), "accepted" | "in_progress"))
        .map(|fase| fase.id))
}

/// `None` quando a fase está cheia.
async fn inserir_no_fim(
    transacao: &mut Transacao<'_>,
    fase_id: Uuid,
    (bloqueio_id, tarefa): (BloqueioId, &TarefaDeConselho),
    agora: OffsetDateTime,
) -> Result<Option<Uuid>, ErroRepositorio> {
    let fase = sqlx::query!(
        r#"SELECT count(*) AS "total!", COALESCE(max(order_index), 0::smallint) AS "ultima!"
         FROM tasks WHERE phase_id = $1"#,
        fase_id,
    )
    .fetch_one(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    if !cabe_mais_uma_tarefa(fase.total.unsigned_abs() as usize) {
        return Ok(None);
    }

    let id = Uuid::new_v4();
    sqlx::query!(
        "INSERT INTO tasks (id, phase_id, order_index, title, description, type, is_required,
            origin, origin_id, origin_text, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, 'other', false, 'blocker', $6, $7, $8, $8)",
        id,
        fase_id,
        fase.ultima + 1,
        tarefa.titulo,
        tarefa.descricao,
        bloqueio_id.para_uuid(),
        tarefa.texto_de_origem,
        agora,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    marcar_fase_alterada(transacao, fase_id, agora).await?;
    Ok(Some(id))
}

/// Uma edição aberta em outra aba não pode apagar a tarefa sem perceber.
async fn marcar_fase_alterada(
    transacao: &mut Transacao<'_>,
    fase_id: Uuid,
    agora: OffsetDateTime,
) -> Result<(), ErroRepositorio> {
    sqlx::query!("UPDATE phases SET updated_at = $2 WHERE id = $1", fase_id, agora)
        .execute(&mut **transacao)
        .await
        .map_err(converter_erro)?;
    Ok(())
}
