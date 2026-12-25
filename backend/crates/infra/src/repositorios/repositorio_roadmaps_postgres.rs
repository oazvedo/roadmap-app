use application::compartilhado::ErroRepositorio;
use application::roadmaps::portas::RepositorioRoadmaps;
use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::roadmaps::{Fase, Roadmap, Skill, StatusFase, Tarefa};
use serde_json::{Value, json};
use sqlx::types::Json;
use sqlx::{PgPool, Postgres, Transaction};
use time::OffsetDateTime;
use uuid::Uuid;

use super::erro::converter_erro;

pub(super) type Transacao<'a> = Transaction<'a, Postgres>;

pub struct RepositorioRoadmapsPostgres {
    pool: PgPool,
}

impl RepositorioRoadmapsPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RepositorioRoadmaps for RepositorioRoadmapsPostgres {
    async fn salvar(
        &self,
        roadmap: &Roadmap,
        chave: Option<ChaveIdempotencia>,
    ) -> Result<(), ErroRepositorio> {
        let mut transacao = self.pool.begin().await.map_err(converter_erro)?;
        inserir_roadmap(&mut transacao, roadmap).await?;
        for fase in roadmap.fases() {
            inserir_fase(&mut transacao, roadmap, fase).await?;
        }
        if let Some(chave) = chave {
            let id = roadmap.id().para_uuid();
            concluir_chave(&mut transacao, roadmap.usuario_id(), id, chave).await?;
        }
        transacao.commit().await.map_err(converter_erro)
    }
}

async fn inserir_roadmap(transacao: &mut Transacao<'_>, roadmap: &Roadmap) -> Result<(), ErroRepositorio> {
    let pedido = roadmap.pedido();
    let origem = roadmap.origem();
    sqlx::query!(
        "INSERT INTO roadmaps (
            id, user_id, target_role, current_job_role, experience_years, current_stack,
            weekly_hours, target_date, goals, status, prompt_version, provider, model,
            created_at, updated_at
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $14)",
        roadmap.id().para_uuid(),
        roadmap.usuario_id().para_uuid(),
        pedido.cargo_alvo(),
        pedido.cargo_atual(),
        pedido.anos_experiencia().map(i16::from),
        Json(pedido.stack()) as _,
        pedido.horas_por_semana().map(i16::from),
        pedido.prazo(),
        pedido.objetivos(),
        roadmap.status().como_texto(),
        origem.versao_prompt,
        origem.provedor.como_texto(),
        origem.modelo,
        roadmap.criado_em(),
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    Ok(())
}

async fn inserir_fase(
    transacao: &mut Transacao<'_>,
    roadmap: &Roadmap,
    fase: &Fase,
) -> Result<(), ErroRepositorio> {
    let fase_id = Uuid::new_v4();
    sqlx::query!(
        "INSERT INTO phases (
            id, roadmap_id, order_index, title, objective, topics, estimated_weeks,
            status, generated_by, created_at, updated_at
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'ai', $9, $9)",
        fase_id,
        roadmap.id().para_uuid(),
        converter_posicao(fase.ordem())?,
        fase.titulo(),
        fase.objetivo(),
        Json(fase.topicos()) as _,
        fase.semanas_estimadas().map(i16::from),
        StatusFase::Proposed.como_texto(),
        roadmap.criado_em(),
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;

    let mut ids_das_tarefas = Vec::new();
    for (posicao, tarefa) in fase.tarefas().iter().enumerate() {
        let ordem = converter_posicao(posicao + 1)?;
        ids_das_tarefas.push(inserir_tarefa(transacao, fase_id, ordem, tarefa, roadmap.criado_em()).await?);
    }
    for skill in fase.skills() {
        let skill_id = inserir_skill(transacao, fase_id, skill, roadmap.criado_em()).await?;
        ligar_tarefas(transacao, skill_id, skill, &ids_das_tarefas).await?;
    }
    Ok(())
}

pub(super) async fn inserir_tarefa(
    transacao: &mut Transacao<'_>,
    fase_id: Uuid,
    ordem: i16,
    tarefa: &Tarefa,
    agora: OffsetDateTime,
) -> Result<Uuid, ErroRepositorio> {
    let id = Uuid::new_v4();
    sqlx::query!(
        "INSERT INTO tasks (id, phase_id, order_index, title, type, is_required, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7)",
        id,
        fase_id,
        ordem,
        tarefa.titulo,
        tarefa.tipo.como_texto(),
        tarefa.obrigatoria,
        agora,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    Ok(id)
}

pub(super) async fn inserir_skill(
    transacao: &mut Transacao<'_>,
    fase_id: Uuid,
    skill: &Skill,
    agora: OffsetDateTime,
) -> Result<Uuid, ErroRepositorio> {
    let id = Uuid::new_v4();
    sqlx::query!(
        "INSERT INTO skills (id, phase_id, name, category, kind, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $6, $6)",
        id,
        fase_id,
        skill.nome,
        skill.categoria.map(|categoria| categoria.como_texto()),
        skill.tipo.como_texto(),
        agora,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    Ok(id)
}

pub(super) async fn ligar_tarefas(
    transacao: &mut Transacao<'_>,
    skill_id: Uuid,
    skill: &Skill,
    ids_das_tarefas: &[Uuid],
) -> Result<(), ErroRepositorio> {
    for posicao in &skill.tarefas {
        let Some(tarefa_id) = ids_das_tarefas.get(*posicao) else {
            return Err(ErroRepositorio::Falha(
                "skill ligada a uma tarefa que não existe".to_string(),
            ));
        };
        sqlx::query!(
            "INSERT INTO skill_tasks (skill_id, task_id) VALUES ($1, $2)",
            skill_id,
            tarefa_id,
        )
        .execute(&mut **transacao)
        .await
        .map_err(converter_erro)?;
    }
    Ok(())
}

/// Sem uma chave em processamento para concluir, outra requisição já respondeu por ela.
pub(super) async fn concluir_chave(
    transacao: &mut Transacao<'_>,
    usuario_id: UsuarioId,
    id_criado: Uuid,
    chave: ChaveIdempotencia,
) -> Result<(), ErroRepositorio> {
    concluir_chave_com(transacao, usuario_id, json!({ "id": id_criado }), chave).await
}

pub(super) async fn concluir_chave_com(
    transacao: &mut Transacao<'_>,
    usuario_id: UsuarioId,
    resposta: Value,
    chave: ChaveIdempotencia,
) -> Result<(), ErroRepositorio> {
    let resultado = sqlx::query!(
        "UPDATE idempotency_keys
         SET status = 'completed', response_status = 201, response_body = $3
         WHERE user_id = $1 AND key = $2 AND status = 'processing'",
        usuario_id.para_uuid(),
        chave.para_uuid(),
        resposta,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    if resultado.rows_affected() != 1 {
        return Err(ErroRepositorio::Conflito);
    }
    Ok(())
}

pub(super) fn converter_posicao(posicao: usize) -> Result<i16, ErroRepositorio> {
    i16::try_from(posicao).map_err(|erro| ErroRepositorio::Falha(erro.to_string()))
}
