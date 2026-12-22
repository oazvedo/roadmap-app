#![allow(clippy::unwrap_used)]

use application::autenticacao::portas::RepositorioUsuarios;
use application::roadmaps::portas::RepositorioRoadmaps;
use domain::compartilhado::UsuarioId;
use domain::ia::ProvedorLlm;
use domain::roadmaps::*;
use domain::usuarios::{Email, HashSenha, Usuario};
use infra::repositorios::*;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

const AGORA: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;

async fn criar_usuario(pool: &PgPool) -> UsuarioId {
    let usuario = Usuario::new(
        Email::new("ana@example.com").unwrap(),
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
    let roadmap = montar_roadmap(criar_usuario(&pool).await);

    RepositorioRoadmapsPostgres::new(pool.clone())
        .salvar(&roadmap)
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
