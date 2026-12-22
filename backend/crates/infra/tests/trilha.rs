#![allow(clippy::unwrap_used)]

use std::time::Duration;

use application::compartilhado::ErroRepositorio;
use application::roadmaps::portas::{RepositorioTrilha, TrilhaAberta};
use domain::compartilhado::UsuarioId;
use domain::roadmaps::*;
use infra::repositorios::RepositorioTrilhaPostgres;
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

const AGORA: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;

async fn criar_usuario(pool: &PgPool, email: &str) -> UsuarioId {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO users (id, email, password_hash, consent_privacy_at, created_at, updated_at)
         VALUES ($1, $2, 'hash', $3, $3, $3)",
    )
    .bind(id)
    .bind(email)
    .bind(AGORA)
    .execute(pool)
    .await
    .unwrap();
    UsuarioId::from(id)
}

/// Duas fases propostas, cada uma com duas tarefas; só a primeira é obrigatória.
async fn criar_rascunho(pool: &PgPool, usuario_id: UsuarioId) -> RoadmapId {
    let id = RoadmapId::new();
    sqlx::query(
        "INSERT INTO roadmaps (id, user_id, target_role, current_job_role, prompt_version, provider, model,
            created_at, updated_at)
         VALUES ($1, $2, 'Tech Lead', 'Pleno', 'v2', 'xai', 'modelo', $3, $3)",
    )
    .bind(id.para_uuid())
    .bind(usuario_id.para_uuid())
    .bind(AGORA)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO phases (id, roadmap_id, order_index, title, objective, generated_by, created_at, updated_at)
         SELECT gen_random_uuid(), $1, ordem, 'Fase', 'Objetivo', 'ai', $2, $2 FROM generate_series(1, 2) ordem",
    )
    .bind(id.para_uuid())
    .bind(AGORA)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO tasks (id, phase_id, order_index, title, type, is_required, created_at, updated_at)
         SELECT gen_random_uuid(), p.id, ordem, 'Tarefa', 'study', ordem = 1, $2, $2
         FROM phases p, generate_series(1, 2) ordem WHERE p.roadmap_id = $1",
    )
    .bind(id.para_uuid())
    .bind(AGORA)
    .execute(pool)
    .await
    .unwrap();
    id
}

async fn abrir(pool: &PgPool, usuario_id: UsuarioId, roadmap_id: RoadmapId) -> Box<dyn TrilhaAberta> {
    RepositorioTrilhaPostgres::new(pool.clone())
        .abrir(usuario_id, roadmap_id)
        .await
        .unwrap()
        .unwrap()
}

async fn aceitar_primeira(pool: &PgPool, usuario_id: UsuarioId, roadmap_id: RoadmapId) -> Trilha {
    let aberta = abrir(pool, usuario_id, roadmap_id).await;
    let mut trilha = aberta.trilha();
    trilha.aceitar(trilha.fases()[0].id).unwrap();
    aberta.salvar(&trilha, AGORA).await.unwrap();
    trilha
}

#[sqlx::test(migrations = "../../migrations")]
async fn grava_o_andamento_e_le_de_volta(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let roadmap_id = criar_rascunho(&pool, ana).await;
    let lida = abrir(&pool, ana, roadmap_id).await.trilha();
    assert_eq!(lida.status(), StatusRoadmap::Draft);
    assert!(lida.fases()[0].tarefas[0].obrigatoria);
    assert!(!lida.fases()[0].tarefas[1].obrigatoria);

    let mut trilha = aceitar_primeira(&pool, ana, roadmap_id).await;
    let depois = AGORA + time::Duration::hours(1);
    let aberta = abrir(&pool, ana, roadmap_id).await;
    assert_eq!(aberta.trilha(), trilha);
    let fase = trilha.fases()[0].clone();
    trilha
        .mudar_tarefa(fase.tarefas[0].id, StatusTarefa::Done)
        .unwrap();
    trilha
        .mudar_tarefa(fase.tarefas[1].id, StatusTarefa::Skipped)
        .unwrap();
    trilha.concluir(fase.id).unwrap();
    aberta.salvar(&trilha, depois).await.unwrap();

    assert_eq!(abrir(&pool, ana, roadmap_id).await.trilha(), trilha);
    let datas_da_fase: (Option<OffsetDateTime>, Option<OffsetDateTime>, OffsetDateTime) =
        sqlx::query_as("SELECT accepted_at, completed_at, updated_at FROM phases WHERE id = $1")
            .bind(fase.id.para_uuid())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(datas_da_fase, (Some(AGORA), Some(depois), depois));
    let conclusoes: Vec<Option<OffsetDateTime>> =
        sqlx::query_scalar("SELECT completed_at FROM tasks WHERE phase_id = $1 ORDER BY order_index")
            .bind(fase.id.para_uuid())
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(conclusoes, [Some(depois), None]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn descartar_sem_salvar_nao_arquiva_o_ativo(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let ativo = criar_rascunho(&pool, ana).await;
    aceitar_primeira(&pool, ana, ativo).await;
    let rascunho = criar_rascunho(&pool, ana).await;

    let mut aberta = abrir(&pool, ana, rascunho).await;
    assert!(aberta.tem_outro_roadmap_ativo().await.unwrap());
    aberta.arquivar_outro_roadmap_ativo(AGORA).await.unwrap();
    assert!(!aberta.tem_outro_roadmap_ativo().await.unwrap());
    drop(aberta);

    let mut aberta = abrir(&pool, ana, rascunho).await;
    assert!(aberta.tem_outro_roadmap_ativo().await.unwrap());
}

#[sqlx::test(migrations = "../../migrations")]
async fn o_banco_recusa_dois_roadmaps_ativos(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let ativo = criar_rascunho(&pool, ana).await;
    aceitar_primeira(&pool, ana, ativo).await;
    let rascunho = criar_rascunho(&pool, ana).await;

    let aberta = abrir(&pool, ana, rascunho).await;
    let mut trilha = aberta.trilha();
    trilha.aceitar(trilha.fases()[0].id).unwrap();

    assert_eq!(
        aberta.salvar(&trilha, AGORA).await.unwrap_err(),
        ErroRepositorio::Conflito
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf04_1_uma_pessoa_nao_abre_a_trilha_nem_ve_o_ativo_de_outra(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let bia = criar_usuario(&pool, "bia@example.com").await;
    let da_ana = criar_rascunho(&pool, ana).await;
    aceitar_primeira(&pool, ana, da_ana).await;
    let da_bia = criar_rascunho(&pool, bia).await;

    let repositorio = RepositorioTrilhaPostgres::new(pool.clone());
    assert!(repositorio.abrir(bia, da_ana).await.unwrap().is_none());
    let mut aberta = abrir(&pool, bia, da_bia).await;
    assert!(!aberta.tem_outro_roadmap_ativo().await.unwrap());
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_segunda_abertura_espera_a_primeira_terminar(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let roadmap_id = criar_rascunho(&pool, ana).await;
    let primeira = abrir(&pool, ana, roadmap_id).await;

    let segunda = tokio::time::timeout(Duration::from_millis(200), abrir(&pool, ana, roadmap_id)).await;
    assert!(segunda.is_err());

    drop(primeira);
    abrir(&pool, ana, roadmap_id).await;
}
