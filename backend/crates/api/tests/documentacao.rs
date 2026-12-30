#![allow(clippy::unwrap_used)]

mod comum;

use api::rotas::{montar_rotas, montar_rotas_com_documentacao};
use axum::Router;
use axum::body::Body;
use axum::http::{HeaderValue, Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use infra::llm::TestadorChaveHttp;
use serde_json::Value;
use tower::ServiceExt;

const ORIGEM_FRONTEND: &str = "http://localhost:5173";
const ORIGEM_DA_API: &str = "http://localhost:8080";
const URL_BANCO_INEXISTENTE: &str = "postgres://ninguem:senha@127.0.0.1:1/inexistente";

fn app(com_documentacao: bool) -> Router {
    let pool = infra::banco::criar_pool(URL_BANCO_INEXISTENTE).unwrap();
    let estado = comum::estado(pool, TestadorChaveHttp::new());
    let origem = HeaderValue::from_static(ORIGEM_FRONTEND);
    if com_documentacao {
        return montar_rotas_com_documentacao(estado, origem, 8080);
    }
    montar_rotas(estado, origem)
}

async fn chamar(app: Router, metodo: Method, caminho: &str) -> (StatusCode, Vec<u8>) {
    let requisicao = Request::builder()
        .method(metodo)
        .uri(caminho)
        .header(header::ORIGIN, ORIGEM_DA_API)
        .body(Body::empty())
        .unwrap();
    let resposta = app.oneshot(requisicao).await.unwrap();
    let status = resposta.status();
    let corpo = resposta.into_body().collect().await.unwrap().to_bytes();

    (status, corpo.to_vec())
}

#[tokio::test]
async fn publica_o_documento_quando_ligada() {
    let (status, corpo) = chamar(app(true), Method::GET, "/api-docs/openapi.json").await;

    assert_eq!(status, StatusCode::OK);
    let documento: Value = serde_json::from_slice(&corpo).unwrap();
    for caminho in [
        "/health",
        "/auth/login",
        "/auth/me",
        "/ai-config",
        "/roadmaps",
        "/roadmaps/{id}/phases/{fase_id}/accept",
        "/roadmaps/{id}/tasks/{tarefa_id}/status",
        "/notes/{id}",
        "/blockers/{id}/tasks/{tarefa_id}",
        "/roadmaps/{id}/phases/{fase_id}/skills",
        "/roadmaps/{id}/phases/{fase_id}/skills/summary",
        "/skills/{id}/status",
    ] {
        assert!(documento["paths"][caminho].is_object(), "falta {caminho}");
    }
}

#[tokio::test]
async fn nao_expoe_a_documentacao_nem_aceita_a_origem_da_api_quando_desligada() {
    let (leitura, _) = chamar(app(false), Method::GET, "/api-docs/openapi.json").await;
    let (alteracao, _) = chamar(app(false), Method::POST, "/auth/logout").await;

    assert_eq!(leitura, StatusCode::NOT_FOUND);
    assert_eq!(alteracao, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn aceita_alteracao_vinda_do_swagger_quando_ligada() {
    let (status, _) = chamar(app(true), Method::POST, "/auth/logout").await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
