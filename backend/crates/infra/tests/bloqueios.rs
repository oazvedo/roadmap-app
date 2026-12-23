#![allow(clippy::unwrap_used)]

use sqlx::PgPool;
use uuid::Uuid;

/// Um roadmap com uma tarefa e uma skill, na ordem (pessoa, roadmap, tarefa, skill).
async fn criar_origens(pool: &PgPool) -> (Uuid, Uuid, Uuid, Uuid) {
    sqlx::query_as(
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
            INSERT INTO tasks (id, phase_id, order_index, title, type, created_at, updated_at)
            SELECT gen_random_uuid(), id, 1, 'Ler', 'study', now(), now() FROM fase
            RETURNING id
         ), skill AS (
            INSERT INTO skills (id, phase_id, name, created_at, updated_at)
            SELECT gen_random_uuid(), id, 'Feedback', now(), now() FROM fase
            RETURNING id
         )
         SELECT roadmap.user_id, roadmap.id, tarefa.id, skill.id FROM roadmap, tarefa, skill",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn inserir(
    pool: &PgPool,
    (usuario, roadmap): (Uuid, Uuid),
    (tarefa, skill): (Option<Uuid>, Option<Uuid>),
    status: &str,
) -> bool {
    sqlx::query(
        "INSERT INTO blockers (id, user_id, roadmap_id, task_id, skill_id, severity, status, summary,
            evidence_note_ids, suggestions, detected_at)
         VALUES (gen_random_uuid(), $1, $2, $3, $4, 'low', $5, 'x', '[]', '[]', now())",
    )
    .bind(usuario)
    .bind(roadmap)
    .bind(tarefa)
    .bind(skill)
    .bind(status)
    .execute(pool)
    .await
    .is_ok()
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_06_7_so_um_bloqueio_aberto_por_tarefa_ou_skill(pool: PgPool) {
    let (usuario, roadmap, tarefa, skill) = criar_origens(&pool).await;
    let dono = (usuario, roadmap);

    for origem in [(Some(tarefa), None), (None, Some(skill))] {
        assert!(inserir(&pool, dono, origem, "resolved").await);
        assert!(inserir(&pool, dono, origem, "open").await);
        assert!(!inserir(&pool, dono, origem, "open").await);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn o_bloqueio_tem_exatamente_uma_origem(pool: PgPool) {
    let (usuario, roadmap, tarefa, skill) = criar_origens(&pool).await;

    for origem in [(None, None), (Some(tarefa), Some(skill))] {
        assert!(!inserir(&pool, (usuario, roadmap), origem, "open").await);
    }
}
