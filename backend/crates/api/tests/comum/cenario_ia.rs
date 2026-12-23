use std::time::Duration;

use api::inicializacao::ClientesLlm;
use api::rotas::montar_rotas;
use axum::Router;
use axum::body::Body;
use axum::http::{HeaderValue, Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use infra::llm::{GeradorHttp, TestadorChaveHttp, UrlsProvedores};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

const ORIGEM: &str = "http://localhost:5173";
pub const CHAVE: &str = "sk-ant-api03-FALSAabcdefghij7f3a";
pub const CHAVE_NOVA: &str = "sk-ant-api03-FALSAqrstuvwxyzabcb21c";

pub struct Cenario {
    pub app: Router,
    pub provedor: MockServer,
}

impl Cenario {
    pub async fn new(pool: &PgPool) -> Self {
        let provedor = MockServer::start().await;
        let clientes = ClientesLlm {
            testador: TestadorChaveHttp::com_urls(urls(&provedor), Duration::from_millis(500)),
            gerador: GeradorHttp::com_urls(urls(&provedor), Duration::from_secs(30)),
        };
        let estado = crate::comum::estado_com(pool.clone(), clientes);
        let app = montar_rotas(estado, HeaderValue::from_static(ORIGEM));
        Self { app, provedor }
    }

    pub async fn provedor_responde(&self, resposta: ResponseTemplate) {
        self.provedor.reset().await;
        Mock::given(any())
            .respond_with(resposta)
            .mount(&self.provedor)
            .await;
    }

    pub async fn chamar(
        &self,
        metodo: Method,
        rota: &str,
        cookie: &str,
        corpo: Value,
    ) -> (StatusCode, String, Value) {
        let requisicao = Request::builder()
            .method(metodo)
            .uri(rota)
            .header(header::ORIGIN, ORIGEM)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, cookie)
            .body(Body::from(corpo.to_string()))
            .unwrap();
        let resposta = self.app.clone().oneshot(requisicao).await.unwrap();
        let status = resposta.status();
        let cookie = match resposta.headers().get(header::SET_COOKIE) {
            Some(valor) => valor.to_str().unwrap().split(';').next().unwrap().to_string(),
            None => String::new(),
        };
        let bytes = resposta.into_body().collect().await.unwrap().to_bytes();

        (
            status,
            cookie,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    #[allow(dead_code)]
    pub async fn postar(&self, rota: &str, cookie: &str, chave: &str, corpo: Value) -> (StatusCode, Value) {
        let requisicao = Request::builder()
            .method(Method::POST)
            .uri(rota)
            .header(header::ORIGIN, ORIGEM)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, cookie)
            .header("idempotency-key", chave)
            .body(Body::from(corpo.to_string()))
            .unwrap();
        let resposta = self.app.clone().oneshot(requisicao).await.unwrap();
        let status = resposta.status();
        let bytes = resposta.into_body().collect().await.unwrap().to_bytes();

        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    pub async fn pessoa(&self, email: &str) -> String {
        let corpo = json!({ "email": email, "password": "senha-bem-longa", "acceptPrivacy": true });
        self.chamar(Method::POST, "/auth/signup", "", corpo).await.1
    }

    pub async fn salvar(&self, cookie: &str, corpo: Value) -> (StatusCode, Value) {
        let (status, _, corpo) = self.chamar(Method::PUT, "/ai-config", cookie, corpo).await;
        (status, corpo)
    }

    pub async fn consultar(&self, cookie: &str) -> (StatusCode, Value) {
        let (status, _, corpo) = self.chamar(Method::GET, "/ai-config", cookie, Value::Null).await;
        (status, corpo)
    }

    pub async fn remover(&self, cookie: &str) -> StatusCode {
        self.chamar(Method::DELETE, "/ai-config", cookie, Value::Null)
            .await
            .0
    }
}

fn urls(provedor: &MockServer) -> UrlsProvedores {
    UrlsProvedores {
        anthropic: provedor.uri(),
        openai: provedor.uri(),
        xai: provedor.uri(),
    }
}

pub fn anthropic(chave: &str) -> Value {
    json!({ "provider": "anthropic", "apiKey": chave })
}
