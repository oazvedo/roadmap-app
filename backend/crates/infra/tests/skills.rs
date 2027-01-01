#![allow(clippy::unwrap_used)]

use application::compartilhado::RequisicaoPagina;
use application::skills::portas::{FaseDoRoadmap, RepositorioSkills};
use domain::compartilhado::UsuarioId;
use domain::roadmaps::{FaseId, RoadmapId};
use domain::skills::StatusSkill;
use infra::repositorios::RepositorioSkillsPostgres;
use sqlx::PgPool;
use uuid::Uuid;

/// Uma fase com a skill "Code review", ligada a uma tarefa concluída.
async fn criar_skill(pool: &PgPool) -> (UsuarioId, FaseDoRoadmap) {
    let (usuario, roadmap, fase): (Uuid, Uuid, Uuid) = sqlx::query_as(
        "WITH pessoa AS (
            INSERT INTO users (id, email, password_hash, consent_privacy_at, created_at, updated_at)
            VALUES (gen_random_uuid(), 'ana@example.com', 'hash', now(), now(), now())
            RETURNING id
         ), roadmap AS (
            INSERT INTO roadmaps (id, user_id, target_role, current_job_role, prompt_version,
                provider, model, created_at, updated_at)
            SELECT gen_random_uuid(), id, 'Tech Lead', 'Dev', 'v2', 'xai', 'm', now(), now()
            FROM pessoa
            RETURNING id, user_id
         ), fase AS (
            INSERT INTO phases (id, roadmap_id, order_index, title, objective, generated_by,
                created_at, updated_at)
            SELECT gen_random_uuid(), id, 1, 'Fase', 'Objetivo', 'ai', now(), now() FROM roadmap
            RETURNING id
         ), tarefa AS (
            INSERT INTO tasks (id, phase_id, order_index, title, type, status, created_at, updated_at)
            SELECT gen_random_uuid(), id, 1, 'Ler', 'study', 'done', now(), now() FROM fase
            RETURNING id
         ), skill AS (
            INSERT INTO skills (id, phase_id, name, created_at, updated_at)
            SELECT gen_random_uuid(), id, 'Code review', now(), now() FROM fase
            RETURNING id
         ), ligacao AS (
            INSERT INTO skill_tasks (skill_id, task_id) SELECT skill.id, tarefa.id FROM skill, tarefa
         )
         SELECT roadmap.user_id, roadmap.id, fase.id FROM roadmap, fase",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let fase = FaseDoRoadmap {
        roadmap_id: RoadmapId::from(roadmap),
        fase_id: FaseId::from(fase),
    };
    (UsuarioId::from(usuario), fase)
}

#[sqlx::test(migrations = "../../migrations")]
async fn rnf_09_so_a_dona_da_fase_le_as_skills(pool: PgPool) {
    let (ana, fase) = criar_skill(&pool).await;
    let outra = UsuarioId::from(Uuid::new_v4());
    let skills = RepositorioSkillsPostgres::new(pool);
    let pagina = RequisicaoPagina::primeiro();

    let da_ana = skills.listar(ana, fase, pagina).await.unwrap().unwrap();
    let status = skills.status_da_fase(ana, fase).await.unwrap();

    assert_eq!(da_ana.total_de_itens, 1);
    assert_eq!(da_ana.itens[0].progresso(), 100);
    assert_eq!(status, Some(vec![StatusSkill::Missing]));
    assert!(skills.listar(outra, fase, pagina).await.unwrap().is_none());
    assert_eq!(skills.status_da_fase(outra, fase).await.unwrap(), None);
}
