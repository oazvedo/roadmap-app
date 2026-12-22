#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "comum/cenario_ia.rs"]
#[allow(dead_code)]
mod cenario_ia;
mod comum;

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use cenario_ia::Cenario;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::time::sleep;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::ResponseTemplate;

const ORIGEM: &str = "http://localhost:5173";
const CHAVE_XAI: &str = "xai-FALSAabcdefghijklmnop7f3a";

fn roadmap_da_ia() -> ResponseTemplate {
    let tarefa = json!({ "title": "Tarefa", "type": "study", "required": true });
    let hard = json!({ "name": "Rust", "kind": "hard", "category": "technical", "tasks": [1] });
    let outra_hard = json!({ "name": "SQL", "kind": "hard", "category": null, "tasks": [] });
    let soft = json!({ "name": "Escuta", "kind": "soft", "category": null, "tasks": [] });
    let fase = json!({
        "title": "Fase", "objective": "Objetivo", "estimatedWeeks": 4, "topics": ["a", "b", "c"],
        "tasks": [tarefa, tarefa, tarefa], "skills": [hard, outra_hard, soft],
    });
    let texto = json!({ "phases": [fase, fase, fase] }).to_string();
    ResponseTemplate::new(200).set_body_json(json!({
        "choices": [{ "message": { "content": texto } }],
        "usage": { "prompt_tokens": 7, "completion_tokens": 9 },
    }))
}

fn pedido(cargo_alvo: &str) -> Value {
    json!({ "currentRole": "Pleno", "targetRole": cargo_alvo, "currentStack": ["Rust"], "weeklyHours": 8 })
}

async fn ana_com_chave(cenario: &Cenario) -> String {
    let ana = cenario.pessoa("ana@example.com").await;
    cenario.provedor_responde(ResponseTemplate::new(200)).await;
    let corpo = json!({ "provider": "xai", "apiKey": CHAVE_XAI });
    assert_eq!(cenario.salvar(&ana, corpo).await.0, StatusCode::OK);
    ana
}

async fn gerar(cenario: &Cenario, cookie: &str, chave: &str, corpo: Value) -> (StatusCode, Value) {
    let requisicao = Request::post("/roadmaps")
        .header(header::ORIGIN, ORIGEM)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, cookie)
        .header("idempotency-key", chave)
        .body(Body::from(corpo.to_string()))
        .unwrap();
    let resposta = cenario.app.clone().oneshot(requisicao).await.unwrap();
    let status = resposta.status();
    let bytes = resposta.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

async fn chamadas(cenario: &Cenario) -> usize {
    cenario.provedor.received_requests().await.unwrap().len()
}

async fn esperar_a_chamada(cenario: &Cenario) {
    for _ in 0..200 {
        if chamadas(cenario).await > 0 {
            return;
        }
        sleep(Duration::from_millis(25)).await;
    }
    panic!("o provedor não foi chamado");
}

async fn status_dos_usos(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT status FROM llm_usage_logs ORDER BY created_at")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn total_de_roadmaps(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM roadmaps")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf03_1_repetir_devolve_o_mesmo_roadmap_sem_nova_chamada(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = ana_com_chave(&cenario).await;
    cenario.provedor_responde(roadmap_da_ia()).await;
    let chave = Uuid::new_v4().to_string();

    let (status, primeira) = gerar(&cenario, &ana, &chave, pedido("Tech Lead")).await;
    let (repetida, segunda) = gerar(&cenario, &ana, &chave, pedido("Tech Lead")).await;
    let (diferente, erro) = gerar(&cenario, &ana, &chave, pedido("Staff")).await;

    assert_eq!((status, repetida), (StatusCode::CREATED, StatusCode::CREATED));
    assert_eq!(primeira["phases"].as_array().unwrap().len(), 3);
    assert_eq!(primeira, segunda);
    assert_eq!(diferente, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(erro["error"]["code"], "idempotency_key_reused");
    assert_eq!(chamadas(&cenario).await, 1);
    assert_eq!(status_dos_usos(&pool).await, ["ok"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf03_7_a_falha_libera_a_chave_de_idempotencia(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = ana_com_chave(&cenario).await;
    let chave = Uuid::new_v4().to_string();

    cenario.provedor_responde(ResponseTemplate::new(401)).await;
    let (falha, erro) = gerar(&cenario, &ana, &chave, pedido("Tech Lead")).await;
    cenario.provedor_responde(roadmap_da_ia()).await;
    let (status, _) = gerar(&cenario, &ana, &chave, pedido("Tech Lead")).await;

    assert_eq!(falha, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(erro["error"]["code"], "invalid_key");
    assert_eq!(status, StatusCode::CREATED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf03_8_uma_geracao_por_vez_por_pessoa(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = ana_com_chave(&cenario).await;
    let demorada = roadmap_da_ia().set_delay(Duration::from_secs(2));
    cenario.provedor_responde(demorada).await;
    let chave = Uuid::new_v4().to_string();
    let outra = Uuid::new_v4().to_string();

    let durante = async {
        esperar_a_chamada(&cenario).await;
        let mesma = gerar(&cenario, &ana, &chave, pedido("Tech Lead")).await;
        let nova = gerar(&cenario, &ana, &outra, pedido("Tech Lead")).await;
        (mesma, nova)
    };
    let (primeira, (mesma, nova)) = tokio::join!(gerar(&cenario, &ana, &chave, pedido("Tech Lead")), durante);

    assert_eq!(primeira.0, StatusCode::CREATED);
    assert_eq!((mesma.0, nova.0), (StatusCode::CONFLICT, StatusCode::CONFLICT));
    assert_eq!(mesma.1["error"]["code"], "request_in_progress");
    assert_eq!(nova.1["error"]["code"], "generation_in_progress");
    assert_eq!(chamadas(&cenario).await, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf03_2_fechar_a_conexao_cancela_a_geracao(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = ana_com_chave(&cenario).await;
    let sem_fim = roadmap_da_ia().set_delay(Duration::from_secs(25));
    cenario.provedor_responde(sem_fim).await;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = listener.local_addr().unwrap();
    let app = cenario.app.clone();
    tokio::spawn(async move { axum::serve(listener, app).await });

    let corpo = pedido("Tech Lead").to_string();
    let requisicao = format!(
        "POST /roadmaps HTTP/1.1\r\nhost: localhost\r\norigin: {ORIGEM}\r\ncookie: {ana}\r\n\
         content-type: application/json\r\nidempotency-key: {}\r\ncontent-length: {}\r\n\r\n{corpo}",
        Uuid::new_v4(),
        corpo.len(),
    );
    let mut conexao = TcpStream::connect(endereco).await.unwrap();
    conexao.write_all(requisicao.as_bytes()).await.unwrap();
    esperar_a_chamada(&cenario).await;
    drop(conexao);
    for _ in 0..200 {
        if !status_dos_usos(&pool).await.is_empty() {
            break;
        }
        sleep(Duration::from_millis(25)).await;
    }

    assert_eq!(status_dos_usos(&pool).await, ["cancelled"]);
    assert_eq!(total_de_roadmaps(&pool).await, 0);
    cenario.provedor_responde(roadmap_da_ia()).await;
    let nova_chave = Uuid::new_v4().to_string();
    let (status, _) = gerar(&cenario, &ana, &nova_chave, pedido("Tech Lead")).await;
    assert_eq!(status, StatusCode::CREATED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn pedido_invalido_nao_chama_o_provedor(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = ana_com_chave(&cenario).await;
    cenario.provedor_responde(roadmap_da_ia()).await;
    let chave = Uuid::new_v4().to_string();
    let mut data_errada = pedido("Tech Lead");
    data_errada["targetDate"] = json!("22/12/2027");

    for (chave, corpo) in [
        ("nao-e-uuid", pedido("Tech Lead")),
        (chave.as_str(), pedido("")),
        (chave.as_str(), data_errada),
        (chave.as_str(), json!({ "currentRole": "Pleno" })),
    ] {
        let (status, erro) = gerar(&cenario, &ana, chave, corpo).await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(erro["error"]["code"], "validation_error");
    }
    assert_eq!(chamadas(&cenario).await, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn sem_chave_de_ia_responde_409(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let chave = Uuid::new_v4().to_string();

    let (status, erro) = gerar(&cenario, &ana, &chave, pedido("Tech Lead")).await;

    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(erro["error"]["code"], "ai_not_configured");
}

#[sqlx::test(migrations = "../../migrations")]
async fn o_cors_aceita_o_cabecalho_de_idempotencia(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let previa = Request::builder()
        .method(Method::OPTIONS)
        .uri("/roadmaps")
        .header(header::ORIGIN, ORIGEM)
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .header(
            header::ACCESS_CONTROL_REQUEST_HEADERS,
            "content-type,idempotency-key",
        )
        .body(Body::empty())
        .unwrap();

    let resposta = cenario.app.clone().oneshot(previa).await.unwrap();

    let permitidos = resposta.headers()[header::ACCESS_CONTROL_ALLOW_HEADERS]
        .to_str()
        .unwrap();
    assert!(permitidos.contains("idempotency-key"));
}
