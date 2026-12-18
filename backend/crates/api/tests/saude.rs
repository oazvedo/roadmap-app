// Em testes, um unwrap que falha é exatamente o que queremos: o teste quebra e mostra onde.
// O clippy.toml já libera unwrap em funções de teste, mas não nas funções auxiliares deste arquivo.
#![allow(clippy::unwrap_used)]

mod comum;

use api::inicializacao::montar_estado_app;
use api::rotas::montar_rotas;
use axum::body::Body;
use axum::http::{HeaderValue, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const ORIGEM_FRONTEND: &str = "http://localhost:5173";
const URL_BANCO_INEXISTENTE: &str = "postgres://ninguem:senha@127.0.0.1:1/inexistente";

struct RespostaRecebida {
    status: StatusCode,
    id_requisicao: Option<String>,
    corpo: Value,
}

async fn chamar_health(pool: PgPool) -> RespostaRecebida {
    let estado = montar_estado_app(pool, comum::politica()).unwrap();
    let app = montar_rotas(estado, HeaderValue::from_static(ORIGEM_FRONTEND));
    let requisicao = Request::get("/health").body(Body::empty()).unwrap();

    let resposta = app.oneshot(requisicao).await.unwrap();

    let status = resposta.status();
    let id_requisicao = resposta
        .headers()
        .get("x-request-id")
        .map(|valor| valor.to_str().unwrap().to_string());
    let bytes = resposta.into_body().collect().await.unwrap().to_bytes();
    let corpo: Value = serde_json::from_slice(&bytes).unwrap();

    RespostaRecebida {
        status,
        id_requisicao,
        corpo,
    }
}

#[sqlx::test]
async fn ca_m1_2_health_retorna_200_com_banco_disponivel(pool: PgPool) {
    let resposta = chamar_health(pool).await;

    assert_eq!(resposta.status, StatusCode::OK);
    assert_eq!(resposta.corpo, json!({ "status": "ok", "database": "ok" }));
}

#[tokio::test]
async fn ca_m1_3_health_retorna_503_com_banco_indisponivel() {
    let pool = infra::banco::criar_pool(URL_BANCO_INEXISTENTE).unwrap();

    let resposta = chamar_health(pool).await;

    assert_eq!(resposta.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        resposta.corpo,
        json!({ "status": "degraded", "database": "unavailable" })
    );
}

#[sqlx::test]
async fn ca_m1_4_resposta_tem_x_request_id(pool: PgPool) {
    let resposta = chamar_health(pool).await;

    let id_requisicao = resposta.id_requisicao.unwrap();
    assert!(!id_requisicao.is_empty());
}
