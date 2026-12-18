#![allow(clippy::unwrap_used)]

mod comum;

use api::inicializacao::montar_estado_app;
use api::rotas::montar_rotas;
use axum::Router;
use axum::body::Body;
use axum::http::{HeaderValue, Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const ORIGEM: &str = "http://localhost:5173";
const EMAIL: &str = "ana@example.com";
const SENHA: &str = "senha-bem-longa";

struct Resposta {
    status: StatusCode,
    cookie: Option<String>,
    corpo: Value,
}

impl Resposta {
    fn par_do_cookie(&self) -> String {
        let cookie = self.cookie.as_ref().unwrap();
        cookie.split(';').next().unwrap().to_string()
    }
}

fn app(pool: &PgPool) -> Router {
    let estado = montar_estado_app(pool.clone(), comum::politica()).unwrap();
    montar_rotas(estado, HeaderValue::from_static(ORIGEM))
}

async fn chamar(app: &Router, metodo: Method, rota: &str, cookie: &str, corpo: &str) -> Resposta {
    let requisicao = Request::builder()
        .method(metodo)
        .uri(rota)
        .header(header::ORIGIN, ORIGEM)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, cookie)
        .body(Body::from(corpo.to_string()))
        .unwrap();
    let resposta = app.clone().oneshot(requisicao).await.unwrap();

    let status = resposta.status();
    let cookie = resposta
        .headers()
        .get(header::SET_COOKIE)
        .map(|valor| valor.to_str().unwrap().to_string());
    let bytes = resposta.into_body().collect().await.unwrap().to_bytes();
    let corpo = serde_json::from_slice(&bytes).unwrap_or(Value::Null);

    Resposta {
        status,
        cookie,
        corpo,
    }
}

async fn cadastrar(app: &Router) -> Resposta {
    let corpo = json!({ "email": EMAIL, "password": SENHA, "acceptPrivacy": true });
    chamar(app, Method::POST, "/auth/signup", "", &corpo.to_string()).await
}

async fn entrar(app: &Router, email: &str, senha: &str) -> Resposta {
    let corpo = json!({ "email": email, "password": senha });
    chamar(app, Method::POST, "/auth/login", "", &corpo.to_string()).await
}

async fn eu(app: &Router, cookie: &str) -> Resposta {
    chamar(app, Method::GET, "/auth/me", cookie, "").await
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf01_3_cadastro_cria_conta_e_cookie_seguro(pool: PgPool) {
    let app = app(&pool);

    let resposta = cadastrar(&app).await;

    assert_eq!(resposta.status, StatusCode::CREATED);
    assert_eq!(resposta.corpo["email"], EMAIL);
    let cookie = resposta.cookie.clone().unwrap();
    for atributo in ["HttpOnly", "Secure", "SameSite=Lax", "Path=/", "Max-Age=86400"] {
        assert!(cookie.contains(atributo), "{atributo}: {cookie}");
    }
    let atual = eu(&app, &resposta.par_do_cookie()).await;
    assert_eq!(atual.status, StatusCode::OK);
    assert_eq!(atual.corpo, resposta.corpo);
    assert_eq!(atual.cookie, None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_01_1_e_01_7_cadastro_recusado(pool: PgPool) {
    let app = app(&pool);
    let sem_aceite = json!({ "email": EMAIL, "password": SENHA }).to_string();

    for corpo in [sem_aceite.as_str(), "isto nao e json"] {
        let recusado = chamar(&app, Method::POST, "/auth/signup", "", corpo).await;
        assert_eq!(recusado.status, StatusCode::BAD_REQUEST);
        assert_eq!(recusado.corpo["error"]["code"], "validation_error");
    }
    assert_eq!(cadastrar(&app).await.status, StatusCode::CREATED);

    let repetido = cadastrar(&app).await;
    assert_eq!(repetido.status, StatusCode::CONFLICT);
    assert_eq!(repetido.corpo["error"]["code"], "email_in_use");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_01_4_e_01_5_login_recusado_e_bloqueado(pool: PgPool) {
    let app = app(&pool);
    cadastrar(&app).await;

    let inexistente = entrar(&app, "bia@example.com", SENHA).await;
    let errada = entrar(&app, EMAIL, "senha-errada").await;
    assert_eq!(errada.status, StatusCode::UNAUTHORIZED);
    assert_eq!(errada.corpo["error"]["code"], "invalid_credentials");
    assert_eq!(inexistente.corpo, errada.corpo);

    for _ in 0..4 {
        entrar(&app, EMAIL, "senha-errada").await;
    }
    let bloqueado = entrar(&app, EMAIL, SENHA).await;
    assert_eq!(bloqueado.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(bloqueado.corpo["error"]["code"], "login_blocked");
    assert_eq!(bloqueado.cookie, None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_01_6_sair_invalida_o_cookie(pool: PgPool) {
    let app = app(&pool);
    cadastrar(&app).await;
    let cookie = entrar(&app, EMAIL, SENHA).await.par_do_cookie();

    let saida = chamar(&app, Method::POST, "/auth/logout", &cookie, "").await;

    assert_eq!(saida.status, StatusCode::NO_CONTENT);
    assert!(saida.cookie.unwrap().contains("Max-Age=0"));
    let depois = eu(&app, &cookie).await;
    assert_eq!(depois.status, StatusCode::UNAUTHORIZED);
    assert_eq!(depois.corpo["error"]["code"], "unauthenticated");
    assert_eq!(eu(&app, "").await.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf01_5_e_11_sessao_renova_e_vence(pool: PgPool) {
    let app = app(&pool);
    let cookie = cadastrar(&app).await.par_do_cookie();
    let envelhecer = "UPDATE sessions SET expires_at = expires_at - INTERVAL '2 hours'";

    sqlx::query(envelhecer).execute(&pool).await.unwrap();
    let renovada = eu(&app, &cookie).await;
    assert!(renovada.cookie.unwrap().contains("Max-Age=86400"));

    let vencer = "UPDATE sessions SET expires_at = now() - INTERVAL '1 second'";
    sqlx::query(vencer).execute(&pool).await.unwrap();
    assert_eq!(eu(&app, &cookie).await.status, StatusCode::UNAUTHORIZED);
}
