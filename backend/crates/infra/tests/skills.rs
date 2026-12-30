#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use application::compartilhado::{ErroAplicacao, Relogio, RequisicaoPagina};
use application::skills::casos_de_uso::{DesfazerStatusSkill, MudarStatusSkill};
use application::skills::portas::{FaseDoRoadmap, RepositorioSkills};
use domain::compartilhado::UsuarioId;
use domain::roadmaps::{ErroTrilha, FaseId, RoadmapId, SkillId};
use domain::skills::{OrigemStatusSkill, StatusSkill};
use infra::relogio::RelogioSistema;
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

async fn preparar(pool: &PgPool) -> (UsuarioId, SkillId, MudarStatusSkill, DesfazerStatusSkill) {
    let (ana, fase) = criar_skill(pool).await;
    sqlx::query("UPDATE phases SET status = 'accepted'")
        .execute(pool)
        .await
        .unwrap();
    let skills = Arc::new(RepositorioSkillsPostgres::new(pool.clone()));
    let pagina = skills.listar(ana, fase, RequisicaoPagina::primeiro()).await;
    let skill = SkillId::from(pagina.unwrap().unwrap().itens[0].id);
    let relogio: Arc<dyn Relogio> = Arc::new(RelogioSistema);
    let mudar = MudarStatusSkill::new(skills.clone(), relogio.clone());
    (ana, skill, mudar, DesfazerStatusSkill::new(skills, relogio))
}

#[sqlx::test(migrations = "../../migrations")]
async fn dois_pedidos_ao_mesmo_tempo_nao_perdem_o_estado_anterior(pool: PgPool) {
    let (ana, skill, mudar, desfazer) = preparar(&pool).await;

    let (primeiro, segundo) = tokio::join!(
        mudar.executar(ana, skill, StatusSkill::InProgress),
        mudar.executar(ana, skill, StatusSkill::Mastered),
    );
    primeiro.unwrap();
    segundo.unwrap();
    let desfeita = desfazer.executar(ana, skill).await.unwrap();

    // Sem a trava, os dois leriam o padrão e o desfazer voltaria para ele.
    assert_eq!(desfeita.historico.atual.origem, OrigemStatusSkill::User);
    assert_eq!(desfeita.historico.anterior, None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn so_a_dona_muda_o_status_e_o_roadmap_arquivado_recusa(pool: PgPool) {
    let (ana, skill, mudar, desfazer) = preparar(&pool).await;
    let outra = UsuarioId::from(Uuid::new_v4());

    let de_outra = mudar.executar(outra, skill, StatusSkill::Mastered).await;
    assert_eq!(de_outra.unwrap_err(), ErroAplicacao::SkillNaoEncontrada);
    sqlx::query("UPDATE roadmaps SET status = 'archived'")
        .execute(&pool)
        .await
        .unwrap();
    let arquivada = desfazer.executar(ana, skill).await.unwrap_err();

    assert_eq!(arquivada, ErroAplicacao::Trilha(ErroTrilha::RoadmapEncerrado));
}
