#![allow(clippy::unwrap_used)]

mod comum;

use api::inicializacao::montar_estado_app;
use api::rotas::montar_rotas;
use axum::body::Body;
use axum::http::{HeaderValue, Method, Request, StatusCode, header};
use axum::response::Response;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

const ORIGEM_FRONTEND: &str = "http://localhost:5173";
const URL_BANCO_INEXISTENTE: &str = "postgres://ninguem:senha@127.0.0.1:1/inexistente";

async fn chamar(metodo: Method, origem: Option<&str>) -> Response {
    let pool = infra::banco::criar_pool(URL_BANCO_INEXISTENTE).unwrap();
    let app = montar_rotas(
        montar_estado_app(pool, comum::politica()).unwrap(),
        HeaderValue::from_static(ORIGEM_FRONTEND),
    );
    let mut requisicao = Request::builder().method(metodo).uri("/health");
    if let Some(origem) = origem {
        requisicao = requisicao.header(header::ORIGIN, origem);
    }

    app.oneshot(requisicao.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn ca_rf01_4_recusa_alteracao_de_outra_origem_ou_sem_origem() {
    for metodo in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
        for origem in [None, Some("http://outro-site.com")] {
            let resposta = chamar(metodo.clone(), origem).await;

            assert_eq!(resposta.status(), StatusCode::FORBIDDEN);
            let bytes = resposta.into_body().collect().await.unwrap().to_bytes();
            let corpo: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(corpo["error"]["code"], json!("forbidden_origin"));
        }
    }
}

#[tokio::test]
async fn ca_rf01_4_aceita_a_origem_do_frontend_e_leituras() {
    let alteracao = chamar(Method::POST, Some(ORIGEM_FRONTEND)).await;
    assert_eq!(alteracao.status(), StatusCode::METHOD_NOT_ALLOWED);
    let permite = &alteracao.headers()[header::ACCESS_CONTROL_ALLOW_CREDENTIALS];
    assert_eq!(permite, "true");

    let leitura = chamar(Method::GET, None).await;
    assert_eq!(leitura.status(), StatusCode::SERVICE_UNAVAILABLE);
}
