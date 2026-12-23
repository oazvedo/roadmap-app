use serde_json::{Value, json};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

/// Roadmap ativo de uma pessoa, com a primeira fase aceita.
pub struct Trilha {
    pub usuario: Uuid,
    pub roadmap: Uuid,
    pub fase: Uuid,
}

pub async fn criar_trilha(pool: &PgPool, email: &str) -> Trilha {
    let (usuario, roadmap, fase): (Uuid, Uuid, Uuid) = sqlx::query_as(
        "WITH roadmap AS (
            INSERT INTO roadmaps (id, user_id, target_role, current_job_role, status, prompt_version,
                provider, model, created_at, updated_at)
            SELECT gen_random_uuid(), id, 'Tech Lead', 'Dev', 'active', 'v2', 'xai', 'm', now(), now()
            FROM users WHERE email = $1
            RETURNING id, user_id
         ), fase AS (
            INSERT INTO phases (id, roadmap_id, order_index, title, objective, status, generated_by,
                created_at, updated_at)
            SELECT gen_random_uuid(), id, 1, 'Fase', 'Objetivo', 'accepted', 'ai', now(), now()
            FROM roadmap
            RETURNING id
         )
         SELECT roadmap.user_id, roadmap.id, fase.id FROM roadmap, fase",
    )
    .bind(email)
    .fetch_one(pool)
    .await
    .unwrap();
    Trilha {
        usuario,
        roadmap,
        fase,
    }
}

pub async fn criar_tarefa(pool: &PgPool, trilha: &Trilha, ordem: i16, titulo: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO tasks (id, phase_id, order_index, title, type, created_at, updated_at)
         VALUES (gen_random_uuid(), $1, $2, $3, 'study', now(), now())
         RETURNING id",
    )
    .bind(trilha.fase)
    .bind(ordem)
    .bind(titulo)
    .fetch_one(pool)
    .await
    .unwrap()
}

pub async fn criar_skill(pool: &PgPool, trilha: &Trilha, nome: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO skills (id, phase_id, name, created_at, updated_at)
         VALUES (gen_random_uuid(), $1, $2, now(), now())
         RETURNING id",
    )
    .bind(trilha.fase)
    .bind(nome)
    .fetch_one(pool)
    .await
    .unwrap()
}

pub async fn criar_nota(pool: &PgPool, trilha: &Trilha, conteudo: &str, dias_atras: i32) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO notes (id, user_id, content, note_date, created_at, updated_at)
         VALUES (gen_random_uuid(), $1, $2, $3::date - $4::int, now(), now())
         RETURNING id",
    )
    .bind(trilha.usuario)
    .bind(conteudo)
    .bind(OffsetDateTime::now_utc().date())
    .bind(dias_atras)
    .fetch_one(pool)
    .await
    .unwrap()
}

pub struct NovoBloqueio {
    pub tarefa: Option<Uuid>,
    pub skill: Option<Uuid>,
    pub severidade: &'static str,
    pub notas: Vec<Uuid>,
}

impl NovoBloqueio {
    pub fn na_tarefa(tarefa: Uuid, severidade: &'static str) -> Self {
        Self {
            tarefa: Some(tarefa),
            skill: None,
            severidade,
            notas: Vec::new(),
        }
    }
}

pub async fn criar_bloqueio(pool: &PgPool, trilha: &Trilha, novo: NovoBloqueio) -> String {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO blockers (id, user_id, roadmap_id, task_id, skill_id, severity, summary,
            evidence_note_ids, suggestions, detected_at)
         VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, 'Travou', $6, $7, now())
         RETURNING id",
    )
    .bind(trilha.usuario)
    .bind(trilha.roadmap)
    .bind(novo.tarefa)
    .bind(novo.skill)
    .bind(novo.severidade)
    .bind(json!(novo.notas))
    .bind(json!(["Pedir ajuda"]))
    .fetch_one(pool)
    .await
    .unwrap();
    id.to_string()
}

pub fn ids(pagina: &Value) -> Vec<&str> {
    let mut ids = Vec::new();
    for item in pagina["items"].as_array().unwrap() {
        ids.push(item["id"].as_str().unwrap());
    }
    ids
}
