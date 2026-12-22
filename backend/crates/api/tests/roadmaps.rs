#![allow(clippy::unwrap_used)]

#[path = "comum/cenario_ia.rs"]
#[allow(dead_code)]
mod cenario_ia;
mod comum;
#[path = "trilha/edicao.rs"]
mod edicao;
#[path = "trilha/fases.rs"]
mod fases;
#[path = "trilha/regeneracao.rs"]
mod regeneracao;

use application::roadmaps::interpretar;
use application::roadmaps::portas::RepositorioRoadmaps;
use axum::http::{Method, StatusCode};
use cenario_ia::Cenario;
use domain::compartilhado::UsuarioId;
use domain::ia::ProvedorLlm;
use domain::roadmaps::{EntradaPedidoRoadmap, OrigemGeracao, PedidoRoadmap, Roadmap};
use infra::repositorios::RepositorioRoadmapsPostgres;
use serde_json::{Value, json};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

fn resposta_da_ia() -> String {
    let fase = json!({
        "title": "Fase", "objective": "Objetivo", "estimatedWeeks": 4, "topics": ["a", "b", "c"],
        "tasks": [
            { "title": "t1", "type": "study", "required": true },
            { "title": "t2", "type": "project", "required": true },
            { "title": "t3", "type": "reading", "required": false },
        ],
        "skills": [
            { "name": "s1", "kind": "hard", "category": "technical", "tasks": [1] },
            { "name": "s2", "kind": "hard", "category": null, "tasks": [] },
            { "name": "s3", "kind": "soft", "category": "communication", "tasks": [] },
        ],
    });
    json!({ "phases": [fase, fase, fase] }).to_string()
}

async fn gravar_roadmap(pool: &PgPool, email: &str) -> Uuid {
    let usuario_id: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
        .bind(email)
        .fetch_one(pool)
        .await
        .unwrap();
    let agora = OffsetDateTime::now_utc();
    let entrada = EntradaPedidoRoadmap {
        cargo_atual: "Pleno",
        cargo_alvo: "Tech Lead",
        anos_experiencia: None,
        stack: &["Rust".to_string()],
        horas_por_semana: Some(8),
        prazo: None,
        objetivos: None,
    };
    let origem = OrigemGeracao {
        provedor: ProvedorLlm::Xai,
        modelo: "modelo".to_string(),
        versao_prompt: "v2".to_string(),
    };
    let pedido = PedidoRoadmap::new(entrada, agora.date()).unwrap();
    let fases = interpretar(&resposta_da_ia()).unwrap();
    let roadmap = Roadmap::novo(UsuarioId::from(usuario_id), pedido, origem, fases, agora).unwrap();
    RepositorioRoadmapsPostgres::new(pool.clone())
        .salvar(&roadmap, None)
        .await
        .unwrap();
    roadmap.id().para_uuid()
}

async fn ler(cenario: &Cenario, cookie: &str, rota: &str) -> (StatusCode, Value) {
    let (status, _, corpo) = cenario.chamar(Method::GET, rota, cookie, Value::Null).await;
    (status, corpo)
}

#[sqlx::test(migrations = "../../migrations")]
async fn devolve_o_roadmap_com_fases_tarefas_e_skills(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let id = gravar_roadmap(&pool, "ana@example.com").await;

    let (status, roadmap) = ler(&cenario, &ana, &format!("/roadmaps/{id}")).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(roadmap["targetRole"], "Tech Lead");
    assert_eq!(roadmap["status"], "draft");
    assert_eq!(roadmap["currentStack"], json!(["Rust"]));
    let fase = &roadmap["phases"][0];
    assert_eq!((&fase["order"], &fase["status"]), (&json!(1), &json!("proposed")));
    assert_eq!(fase["tasks"][2]["isRequired"], false);
    assert_eq!(fase["tasks"][1]["type"], "project");
    assert_eq!(fase["skills"][0]["taskIds"], json!([fase["tasks"][1]["id"]]));
    assert_eq!(fase["skills"][2]["kind"], "soft");
}

#[sqlx::test(migrations = "../../migrations")]
async fn lista_no_formato_paginado(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    for _ in 0..3 {
        gravar_roadmap(&pool, "ana@example.com").await;
    }

    let (status, padrao) = ler(&cenario, &ana, "/roadmaps").await;
    let (_, segunda) = ler(&cenario, &ana, "/roadmaps?page=2&pageSize=2").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!((&padrao["page"], &padrao["pageSize"]), (&json!(1), &json!(20)));
    assert_eq!(padrao["items"][0]["phaseCount"], 3);
    assert_eq!(segunda["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        (&segunda["totalItems"], &segunda["totalPages"]),
        (&json!(3), &json!(2))
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn recusa_paginacao_invalida(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;

    for consulta in ["page=0", "pageSize=101", "pageSize=0", "page=abc", "page=-1"] {
        let (status, corpo) = ler(&cenario, &ana, &format!("/roadmaps?{consulta}")).await;

        assert_eq!(status, StatusCode::BAD_REQUEST, "{consulta}");
        assert_eq!(corpo["error"]["code"], "validation_error");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf03_3_roadmap_de_outra_pessoa_responde_404(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    cenario.pessoa("ana@example.com").await;
    let bia = cenario.pessoa("bia@example.com").await;
    let id = gravar_roadmap(&pool, "ana@example.com").await;

    for rota in [format!("/roadmaps/{id}"), "/roadmaps/nao-e-uuid".to_string()] {
        let (status, corpo) = ler(&cenario, &bia, &rota).await;

        assert_eq!(status, StatusCode::NOT_FOUND, "{rota}");
        assert_eq!(corpo["error"]["code"], "roadmap_not_found");
    }
    let (_, lista) = ler(&cenario, &bia, "/roadmaps").await;
    assert_eq!(lista["totalItems"], 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn sem_sessao_responde_401(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;

    for rota in ["/roadmaps".to_string(), format!("/roadmaps/{}", Uuid::new_v4())] {
        assert_eq!(ler(&cenario, "", &rota).await.0, StatusCode::UNAUTHORIZED);
    }
}
