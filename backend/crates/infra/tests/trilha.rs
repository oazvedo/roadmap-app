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

fn tarefa(titulo: &str) -> Tarefa {
    Tarefa {
        titulo: titulo.to_string(),
        tipo: TipoTarefa::Project,
        obrigatoria: true,
    }
}

fn skill(nome: &str, tarefas: Vec<usize>) -> Skill {
    Skill {
        nome: nome.to_string(),
        tipo: TipoSkill::Hard,
        categoria: None,
        tarefas,
    }
}

fn edicao(tarefas: Vec<(Option<TarefaId>, Tarefa)>, skills: Vec<(Option<SkillId>, Skill)>) -> EdicaoFase {
    let (ids_das_tarefas, tarefas) = tarefas.into_iter().unzip();
    let (ids_das_skills, skills) = skills.into_iter().unzip();
    let entrada = EntradaEdicaoFase {
        dados: DadosFase {
            titulo: "Editada".to_string(),
            objetivo: "Outro".to_string(),
            semanas_estimadas: Some(3),
            topicos: vec!["Tópico".to_string()],
            tarefas,
            skills,
        },
        ids_das_tarefas,
        ids_das_skills,
    };
    EdicaoFase::nova(1, entrada).unwrap()
}

async fn gravar(pool: &PgPool, ana: UsuarioId, roadmap_id: RoadmapId, edicao: EdicaoFase) {
    let mut aberta = abrir(pool, ana, roadmap_id).await;
    let trilha = aberta.trilha();
    let fase_id = trilha.fases()[0].id;
    let depois = AGORA + time::Duration::hours(1);
    aberta
        .gravar_conteudo(fase_id, &edicao, Some(AutorFase::Pessoa), depois)
        .await
        .unwrap();
    aberta.salvar(&trilha, depois).await.unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf04_2_editar_mantem_o_id_e_o_status_do_que_ficou(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let roadmap_id = criar_rascunho(&pool, ana).await;
    let mut trilha = aceitar_primeira(&pool, ana, roadmap_id).await;
    let [primeira, segunda] = [0, 1].map(|posicao| trilha.fases()[0].tarefas[posicao].id);
    trilha.mudar_tarefa(segunda, StatusTarefa::Done).unwrap();
    let aberta = abrir(&pool, ana, roadmap_id).await;
    aberta.salvar(&trilha, AGORA).await.unwrap();
    let skills = vec![(None, skill("Rust", vec![1])), (None, skill("SQL", vec![]))];
    let trocadas = vec![(Some(segunda), tarefa("B")), (Some(primeira), tarefa("A"))];
    gravar(&pool, ana, roadmap_id, edicao(trocadas, skills)).await;

    let ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM skills ORDER BY name")
        .fetch_all(&pool)
        .await
        .unwrap();
    let [rust, sql] = [ids[0], ids[1]].map(SkillId::from);
    sqlx::query("UPDATE skills SET status = 'mastered' WHERE id = $1")
        .bind(ids[0])
        .execute(&pool)
        .await
        .unwrap();
    let com_nomes_trocados = vec![
        (Some(rust), skill("SQL", vec![0, 1])),
        (Some(sql), skill("Rust", vec![])),
    ];
    let com_uma_nova = vec![(Some(segunda), tarefa("B2")), (None, tarefa("C"))];
    gravar(&pool, ana, roadmap_id, edicao(com_uma_nova, com_nomes_trocados)).await;

    let tarefas: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT t.id, t.title, t.status FROM tasks t JOIN phases p ON p.id = t.phase_id
         WHERE p.roadmap_id = $1 AND p.order_index = 1 ORDER BY t.order_index",
    )
    .bind(roadmap_id.para_uuid())
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        tarefas[0],
        (segunda.para_uuid(), "B2".to_string(), "done".to_string())
    );
    assert_eq!((tarefas[1].1.as_str(), tarefas[1].2.as_str()), ("C", "todo"));
    assert_eq!(tarefas.len(), 2);
    let skill_mantida: (String, String, i64) = sqlx::query_as(
        "SELECT name, status, (SELECT count(*) FROM skill_tasks WHERE skill_id = id) FROM skills WHERE id = $1",
    )
    .bind(ids[0])
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(skill_mantida, ("SQL".to_string(), "mastered".to_string(), 2));
}

#[sqlx::test(migrations = "../../migrations")]
async fn tarefa_de_outra_fase_e_conflito(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let roadmap_id = criar_rascunho(&pool, ana).await;
    let mut aberta = abrir(&pool, ana, roadmap_id).await;
    let trilha = aberta.trilha();
    let de_outra = trilha.fases()[1].tarefas[0].id;
    let edicao = edicao(
        vec![(Some(de_outra), tarefa("A"))],
        vec![(None, skill("Rust", vec![]))],
    );

    let erro = aberta
        .gravar_conteudo(trilha.fases()[0].id, &edicao, None, AGORA)
        .await;

    assert_eq!(erro.unwrap_err(), ErroRepositorio::Conflito);
}

#[sqlx::test(migrations = "../../migrations")]
async fn grava_a_nova_ordem_das_fases(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let roadmap_id = criar_rascunho(&pool, ana).await;
    let aberta = abrir(&pool, ana, roadmap_id).await;
    let mut trilha = aberta.trilha();
    let [primeira, segunda] = [0, 1].map(|posicao| trilha.fases()[posicao].id);
    trilha.reordenar(&[segunda, primeira]).unwrap();

    aberta.salvar(&trilha, AGORA).await.unwrap();

    assert_eq!(abrir(&pool, ana, roadmap_id).await.trilha(), trilha);
}
