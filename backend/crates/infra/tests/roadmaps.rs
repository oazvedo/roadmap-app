#![allow(clippy::unwrap_used)]

use application::autenticacao::portas::RepositorioUsuarios;
use application::compartilhado::*;
use application::roadmaps::casos_de_uso::{ListarRoadmaps, ObterRoadmap};
use application::roadmaps::portas::{RegistroUsoLlm, RepositorioRoadmaps, UsoLlm};
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::ia::ProvedorLlm;
use domain::roadmaps::*;
use domain::usuarios::{Email, HashSenha, Usuario};
use infra::repositorios::*;
use serde_json::json;
use sqlx::PgPool;
use std::sync::Arc;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const AGORA: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;

async fn criar_usuario(pool: &PgPool, email: &str) -> UsuarioId {
    let usuario = Usuario::new(
        Email::new(email).unwrap(),
        HashSenha::new("hash".to_string()),
        AGORA,
        AGORA,
    );
    RepositorioUsuariosPostgres::new(pool.clone())
        .salvar(&usuario)
        .await
        .unwrap();
    usuario.id()
}

fn dados_da_fase() -> DadosFase {
    let mut tarefas = Vec::new();
    for titulo in ["t1", "t2", "t3"] {
        tarefas.push(Tarefa {
            titulo: titulo.to_string(),
            tipo: TipoTarefa::Study,
            obrigatoria: titulo != "t3",
        });
    }
    let mut skills = Vec::new();
    for (nome, tipo, ligadas) in [
        ("s1", TipoSkill::Hard, vec![0, 2]),
        ("s2", TipoSkill::Hard, vec![1]),
        ("s3", TipoSkill::Soft, vec![]),
    ] {
        skills.push(Skill {
            nome: nome.to_string(),
            tipo,
            categoria: Some(CategoriaSkill::Technical),
            tarefas: ligadas,
        });
    }
    DadosFase {
        titulo: "Fase".to_string(),
        objetivo: "Objetivo".to_string(),
        semanas_estimadas: Some(4),
        topicos: vec!["a".to_string(), "b".to_string(), "c".to_string()],
        tarefas,
        skills,
    }
}

fn montar_roadmap(usuario_id: UsuarioId) -> Roadmap {
    let stack = ["Rust".to_string()];
    let entrada = EntradaPedidoRoadmap {
        cargo_atual: "Pleno",
        cargo_alvo: "Tech Lead",
        anos_experiencia: Some(5),
        stack: &stack,
        horas_por_semana: Some(8),
        prazo: Some((AGORA + Duration::weeks(30)).date()),
        objetivos: Some("Liderar"),
    };
    let origem = OrigemGeracao {
        provedor: ProvedorLlm::Xai,
        modelo: "grok-4.7".to_string(),
        versao_prompt: "v1".to_string(),
    };
    let fases = vec![dados_da_fase(), dados_da_fase(), dados_da_fase()];
    let pedido = PedidoRoadmap::new(entrada, AGORA.date()).unwrap();
    Roadmap::novo(usuario_id, pedido, origem, fases, AGORA).unwrap()
}

fn requisicao_de(usuario_id: UsuarioId) -> RequisicaoIdempotente {
    RequisicaoIdempotente {
        usuario_id,
        chave: ChaveIdempotencia::from(Uuid::new_v4()),
        metodo: "POST".to_string(),
        caminho: "/roadmaps".to_string(),
        hash_do_corpo: "a".repeat(64),
    }
}

async fn contar(pool: &PgPool, tabela: &'static str) -> i64 {
    let consulta = match tabela {
        "roadmaps" => "SELECT count(*) FROM roadmaps",
        "phases" => "SELECT count(*) FROM phases",
        "tasks" => "SELECT count(*) FROM tasks",
        "skills" => "SELECT count(*) FROM skills",
        _ => "SELECT count(*) FROM skill_tasks",
    };
    sqlx::query_scalar(consulta).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn grava_o_roadmap_inteiro(pool: PgPool) {
    let roadmap = montar_roadmap(criar_usuario(&pool, "ana@example.com").await);

    RepositorioRoadmapsPostgres::new(pool.clone())
        .salvar(&roadmap, None)
        .await
        .unwrap();

    for (tabela, total) in [
        ("roadmaps", 1),
        ("phases", 3),
        ("tasks", 9),
        ("skills", 9),
        ("skill_tasks", 9),
    ] {
        assert_eq!(contar(&pool, tabela).await, total, "{tabela}");
    }
    let tarefas_de_s1: Vec<String> = sqlx::query_scalar(
        "SELECT t.title FROM tasks t
         JOIN skill_tasks st ON st.task_id = t.id
         JOIN skills s ON s.id = st.skill_id AND s.phase_id = t.phase_id
         JOIN phases p ON p.id = t.phase_id
         WHERE s.name = 's1' AND p.order_index = 2
         ORDER BY t.order_index",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(tarefas_de_s1, ["t1", "t3"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf03_1_salvar_conclui_a_chave_com_o_id(pool: PgPool) {
    let roadmap = montar_roadmap(criar_usuario(&pool, "ana@example.com").await);
    let requisicao = requisicao_de(roadmap.usuario_id());
    let chaves = RepositorioIdempotenciaPostgres::new(pool.clone());
    chaves.reservar(&requisicao, AGORA).await.unwrap();

    RepositorioRoadmapsPostgres::new(pool.clone())
        .salvar(&roadmap, Some(requisicao.chave))
        .await
        .unwrap();

    let resposta = json!({ "id": roadmap.id().para_uuid().to_string() });
    let repetida = chaves.reservar(&requisicao, AGORA).await.unwrap();
    assert_eq!(repetida, Reserva::Concluida { resposta });
}

#[sqlx::test(migrations = "../../migrations")]
async fn sem_a_chave_em_processamento_nada_e_gravado(pool: PgPool) {
    let roadmap = montar_roadmap(criar_usuario(&pool, "ana@example.com").await);
    let chave = ChaveIdempotencia::from(Uuid::new_v4());

    let erro = RepositorioRoadmapsPostgres::new(pool.clone())
        .salvar(&roadmap, Some(chave))
        .await
        .unwrap_err();

    assert_eq!(erro, ErroRepositorio::Conflito);
    assert_eq!(contar(&pool, "roadmaps").await, 0);
    assert_eq!(contar(&pool, "tasks").await, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf03_5_registra_o_uso_mesmo_com_tokens_absurdos(pool: PgPool) {
    let uso = UsoLlm {
        usuario_id: criar_usuario(&pool, "ana@example.com").await,
        funcionalidade: "roadmap_generation",
        provedor: ProvedorLlm::Xai,
        modelo: "grok-4.7".to_string(),
        versao_prompt: "v1".to_string(),
        tokens_entrada: None,
        tokens_saida: Some(u32::MAX),
        latencia_ms: 1200,
        status: "timeout",
        criado_em: AGORA,
    };

    RegistroUsoLlmPostgres::new(pool.clone()).registrar(uso).await;

    let gravado: (String, Option<i32>, Option<i32>, i32) =
        sqlx::query_as("SELECT status, input_tokens, output_tokens, latency_ms FROM llm_usage_logs")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(gravado, ("timeout".to_string(), None, Some(i32::MAX), 1200));
}

#[sqlx::test(migrations = "../../migrations")]
async fn le_o_roadmap_como_foi_gravado(pool: PgPool) {
    let roadmap = montar_roadmap(criar_usuario(&pool, "ana@example.com").await);
    RepositorioRoadmapsPostgres::new(pool.clone())
        .salvar(&roadmap, None)
        .await
        .unwrap();

    let lido = ObterRoadmap::new(Arc::new(ConsultaRoadmapsPostgres::new(pool)))
        .executar(roadmap.usuario_id(), roadmap.id())
        .await
        .unwrap();

    assert_eq!(lido.id, roadmap.id().para_uuid());
    assert_eq!(
        (lido.cargo_alvo.as_str(), lido.status.as_str()),
        ("Tech Lead", "draft")
    );
    assert_eq!(lido.stack, ["Rust"]);
    assert_eq!(lido.prazo, roadmap.pedido().prazo());
    assert_eq!(lido.fases.len(), 3);
    let fase = &lido.fases[1];
    assert_eq!((fase.ordem, fase.status.as_str()), (2, "proposed"));
    assert_eq!(fase.topicos, ["a", "b", "c"]);
    assert_eq!(fase.tarefas[2].titulo, "t3");
    assert!(!fase.tarefas[2].obrigatoria);
    assert_eq!(fase.skills[0].nome, "s1");
    assert_eq!(fase.skills[0].tarefas, [fase.tarefas[0].id, fase.tarefas[2].id]);
    assert_eq!(fase.skills[2].tipo, "soft");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf03_3_uma_pessoa_nao_ve_o_roadmap_de_outra(pool: PgPool) {
    let roadmap = montar_roadmap(criar_usuario(&pool, "ana@example.com").await);
    let bia = criar_usuario(&pool, "bia@example.com").await;
    RepositorioRoadmapsPostgres::new(pool.clone())
        .salvar(&roadmap, None)
        .await
        .unwrap();
    let consulta = Arc::new(ConsultaRoadmapsPostgres::new(pool));
    let pagina = RequisicaoPagina::new(1, 20).unwrap();

    let lido = ObterRoadmap::new(consulta.clone())
        .executar(bia, roadmap.id())
        .await;
    let lista = ListarRoadmaps::new(consulta).executar(bia, pagina).await.unwrap();

    assert_eq!(lido.unwrap_err(), ErroAplicacao::RoadmapNaoEncontrado);
    assert_eq!((lista.itens.len(), lista.total_de_itens), (0, 0));
}

#[sqlx::test(migrations = "../../migrations")]
async fn lista_em_paginas_do_mais_novo_para_o_mais_antigo(pool: PgPool) {
    let usuario_id = criar_usuario(&pool, "ana@example.com").await;
    let repositorio = RepositorioRoadmapsPostgres::new(pool.clone());
    let mut ids = Vec::new();
    for _ in 0..3 {
        let roadmap = montar_roadmap(usuario_id);
        repositorio.salvar(&roadmap, None).await.unwrap();
        ids.push(roadmap.id().para_uuid());
    }
    // O primeiro fica mais novo; os outros empatam e saem pelo id, do maior para o menor.
    sqlx::query("UPDATE roadmaps SET created_at = created_at + interval '1 day' WHERE id = $1")
        .bind(ids[0])
        .execute(&pool)
        .await
        .unwrap();
    ids[1..].sort_by(|a, b| b.cmp(a));

    let listar = ListarRoadmaps::new(Arc::new(ConsultaRoadmapsPostgres::new(pool)));
    let mut listados = Vec::new();
    for numero in [1, 2] {
        let pagina = RequisicaoPagina::new(numero, 2).unwrap();
        let resultado = listar.executar(usuario_id, pagina).await.unwrap();
        assert_eq!((resultado.total_de_itens, resultado.total_de_paginas()), (3, 2));
        for item in resultado.itens {
            assert_eq!(item.total_de_fases, 3);
            listados.push(item.id);
        }
    }

    assert_eq!(listados, ids);
}
