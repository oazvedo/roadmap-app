use application::compartilhado::ErroRepositorio;
use domain::roadmaps::{AutorFase, EdicaoFase, Fase, FaseId, Skill, SkillId, Tarefa, TarefaId};
use sqlx::types::Json;
use time::OffsetDateTime;
use uuid::Uuid;

use super::erro::converter_erro;
use super::repositorio_roadmaps_postgres::{
    Transacao, converter_posicao, inserir_skill, inserir_tarefa, ligar_tarefas,
};

pub async fn gravar(
    transacao: &mut Transacao<'_>,
    fase_id: FaseId,
    edicao: &EdicaoFase,
    autor: Option<AutorFase>,
    agora: OffsetDateTime,
) -> Result<(), ErroRepositorio> {
    gravar_fase(transacao, fase_id, edicao.conteudo(), autor, agora).await?;
    let ids_das_tarefas = gravar_tarefas(transacao, fase_id, edicao, agora).await?;
    gravar_skills(transacao, fase_id, edicao, &ids_das_tarefas, agora).await
}

async fn gravar_fase(
    transacao: &mut Transacao<'_>,
    fase_id: FaseId,
    conteudo: &Fase,
    autor: Option<AutorFase>,
    agora: OffsetDateTime,
) -> Result<(), ErroRepositorio> {
    sqlx::query!(
        "UPDATE phases
         SET title = $2, objective = $3, topics = $4, estimated_weeks = $5,
            generated_by = COALESCE($6, generated_by), updated_at = $7
         WHERE id = $1",
        fase_id.para_uuid(),
        conteudo.titulo(),
        conteudo.objetivo(),
        Json(conteudo.topicos()) as _,
        conteudo.semanas_estimadas().map(i16::from),
        autor.map(AutorFase::como_texto),
        agora,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    Ok(())
}

/// Devolve os ids na ordem da edição, com os das tarefas novas.
async fn gravar_tarefas(
    transacao: &mut Transacao<'_>,
    fase_id: FaseId,
    edicao: &EdicaoFase,
    agora: OffsetDateTime,
) -> Result<Vec<Uuid>, ErroRepositorio> {
    let mantidas: Vec<Uuid> = edicao
        .ids_das_tarefas()
        .iter()
        .flatten()
        .map(|id| id.para_uuid())
        .collect();
    sqlx::query!(
        "DELETE FROM tasks WHERE phase_id = $1 AND id <> ALL($2)",
        fase_id.para_uuid(),
        &mantidas,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    // Posições negativas até o fim: duas tarefas trocando de lugar não podem colidir no UNIQUE.
    sqlx::query!(
        "UPDATE tasks SET order_index = -order_index WHERE phase_id = $1",
        fase_id.para_uuid(),
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;

    let mut ids = Vec::new();
    for (posicao, tarefa) in edicao.conteudo().tarefas().iter().enumerate() {
        let ordem = converter_posicao(posicao + 1)?;
        match edicao.ids_das_tarefas().get(posicao).copied().flatten() {
            Some(id) => {
                atualizar_tarefa(transacao, (fase_id, id), ordem, tarefa, agora).await?;
                ids.push(id.para_uuid());
            }
            None => ids.push(inserir_tarefa(transacao, fase_id.para_uuid(), ordem, tarefa, agora).await?),
        }
    }
    Ok(ids)
}

async fn atualizar_tarefa(
    transacao: &mut Transacao<'_>,
    (fase_id, id): (FaseId, TarefaId),
    ordem: i16,
    tarefa: &Tarefa,
    agora: OffsetDateTime,
) -> Result<(), ErroRepositorio> {
    let resultado = sqlx::query!(
        "UPDATE tasks SET order_index = $3, title = $4, type = $5, is_required = $6, updated_at = $7
         WHERE id = $1 AND phase_id = $2",
        id.para_uuid(),
        fase_id.para_uuid(),
        ordem,
        tarefa.titulo,
        tarefa.tipo.como_texto(),
        tarefa.obrigatoria,
        agora,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    exigir_da_fase(resultado.rows_affected())
}

async fn gravar_skills(
    transacao: &mut Transacao<'_>,
    fase_id: FaseId,
    edicao: &EdicaoFase,
    ids_das_tarefas: &[Uuid],
    agora: OffsetDateTime,
) -> Result<(), ErroRepositorio> {
    let mantidas: Vec<Uuid> = edicao
        .ids_das_skills()
        .iter()
        .flatten()
        .map(|id| id.para_uuid())
        .collect();
    sqlx::query!(
        "DELETE FROM skills WHERE phase_id = $1 AND id <> ALL($2)",
        fase_id.para_uuid(),
        &mantidas,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    // O id no lugar do nome até o fim: duas skills trocando de nome não podem colidir no UNIQUE.
    sqlx::query!(
        "UPDATE skills SET name = id::text WHERE phase_id = $1",
        fase_id.para_uuid(),
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;

    for (posicao, skill) in edicao.conteudo().skills().iter().enumerate() {
        let id = match edicao.ids_das_skills().get(posicao).copied().flatten() {
            Some(id) => {
                atualizar_skill(transacao, fase_id, id, skill, agora).await?;
                id.para_uuid()
            }
            None => inserir_skill(transacao, fase_id.para_uuid(), skill, agora).await?,
        };
        ligar_tarefas(transacao, id, skill, ids_das_tarefas).await?;
    }
    Ok(())
}

/// Os vínculos com as tarefas saem aqui e são refeitos a partir da edição.
async fn atualizar_skill(
    transacao: &mut Transacao<'_>,
    fase_id: FaseId,
    id: SkillId,
    skill: &Skill,
    agora: OffsetDateTime,
) -> Result<(), ErroRepositorio> {
    let resultado = sqlx::query!(
        "UPDATE skills SET name = $3, category = $4, kind = $5, updated_at = $6
         WHERE id = $1 AND phase_id = $2",
        id.para_uuid(),
        fase_id.para_uuid(),
        skill.nome,
        skill.categoria.map(|categoria| categoria.como_texto()),
        skill.tipo.como_texto(),
        agora,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    exigir_da_fase(resultado.rows_affected())?;
    sqlx::query!("DELETE FROM skill_tasks WHERE skill_id = $1", id.para_uuid())
        .execute(&mut **transacao)
        .await
        .map_err(converter_erro)?;
    Ok(())
}

fn exigir_da_fase(linhas: u64) -> Result<(), ErroRepositorio> {
    if linhas == 0 {
        return Err(ErroRepositorio::Conflito);
    }
    Ok(())
}
