#![allow(clippy::unwrap_used)]

#[path = "comum/cenario_ia.rs"]
mod cenario_ia;
mod comum;

use std::time::Duration;

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;
use wiremock::ResponseTemplate;

use cenario_ia::{CHAVE, CHAVE_NOVA, Cenario, anthropic};

async fn contar_configs(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM llm_provider_configs")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_02_4_salva_e_consulta_so_com_a_chave_mascarada(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    cenario.provedor_responde(ResponseTemplate::new(200)).await;
    assert_eq!(cenario.consultar("").await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(
        cenario.salvar("", anthropic(CHAVE)).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(cenario.remover("").await, StatusCode::UNAUTHORIZED);
    let ana = cenario.pessoa("ana@example.com").await;
    assert_eq!(
        cenario.consultar(&ana).await.1["error"]["code"],
        "ai_config_not_found"
    );

    let (status, salva) = cenario.salvar(&ana, anthropic(CHAVE)).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(salva["provider"], "anthropic");
    assert_eq!(salva["maskedKey"], "sk-ant-••••7f3a");
    assert_eq!(salva["status"], "valid");
    assert!(salva["lastTestedAt"].as_str().unwrap().contains('T'));
    let (status, consultada) = cenario.consultar(&ana).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(consultada["maskedKey"], salva["maskedKey"]);
    assert!(!format!("{salva}{consultada}").contains(CHAVE));
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_02_2_e_02_3_falhas_do_teste_nao_salvam(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let demora = ResponseTemplate::new(200).set_delay(Duration::from_secs(2));
    let casos = [
        (ResponseTemplate::new(401), "invalid_key", false),
        (ResponseTemplate::new(429), "rate_limited", true),
        (ResponseTemplate::new(402), "quota_exceeded", true),
        (ResponseTemplate::new(503), "provider_unavailable", true),
        (demora, "timeout", true),
    ];

    for (resposta, codigo, pode_salvar) in casos {
        cenario.provedor_responde(resposta).await;

        let (status, corpo) = cenario.salvar(&ana, anthropic(CHAVE)).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{codigo}");
        assert_eq!(corpo["error"]["code"], codigo);
        assert_eq!(corpo["error"]["canSaveAnyway"] == true, pode_salvar, "{codigo}");
    }
    assert_eq!(contar_configs(&pool).await, 0);

    cenario.provedor_responde(ResponseTemplate::new(429)).await;
    let mut confirmada = anthropic(CHAVE);
    confirmada["saveEvenIfUnverified"] = json!(true);
    assert_eq!(cenario.salvar(&ana, confirmada).await.1["status"], "unverified");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_02_5_e_rf02_6_repetir_e_trocar_mantem_uma_configuracao(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    cenario.provedor_responde(ResponseTemplate::new(200)).await;
    let ana = cenario.pessoa("ana@example.com").await;

    for _ in 0..2 {
        assert_eq!(cenario.salvar(&ana, anthropic(CHAVE)).await.0, StatusCode::OK);
    }
    assert_eq!(contar_configs(&pool).await, 1);
    cenario.salvar(&ana, anthropic(CHAVE_NOVA)).await;

    assert_eq!(contar_configs(&pool).await, 1);
    assert_eq!(cenario.consultar(&ana).await.1["maskedKey"], "sk-ant-••••b21c");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_02_6_e_rf02_5_remover_so_apaga_a_propria_configuracao(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    cenario.provedor_responde(ResponseTemplate::new(200)).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let bia = cenario.pessoa("bia@example.com").await;
    cenario.salvar(&ana, anthropic(CHAVE)).await;

    assert_eq!(cenario.consultar(&bia).await.0, StatusCode::NOT_FOUND);
    assert_eq!(cenario.remover(&bia).await, StatusCode::NO_CONTENT);
    assert_eq!(cenario.consultar(&ana).await.0, StatusCode::OK);

    assert_eq!(cenario.remover(&ana).await, StatusCode::NO_CONTENT);
    assert_eq!(cenario.remover(&ana).await, StatusCode::NO_CONTENT);
    assert_eq!(cenario.consultar(&ana).await.0, StatusCode::NOT_FOUND);
    assert_eq!(contar_configs(&pool).await, 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf02_4_entrada_recusada_nao_chega_ao_provedor(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let compativel = |url: &str| json!({ "provider": "openai_compatible", "baseUrl": url, "apiKey": CHAVE });
    let casos = [
        (
            compativel("http://gateway.exemplo.com"),
            StatusCode::BAD_REQUEST,
            "validation_error",
        ),
        (
            compativel("https://127.0.0.1/v1"),
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_base_url",
        ),
        (
            json!({ "provider": "anthropic" }),
            StatusCode::BAD_REQUEST,
            "validation_error",
        ),
    ];

    for (corpo, esperado, codigo) in casos {
        let (status, resposta) = cenario.salvar(&ana, corpo).await;

        assert_eq!(status, esperado, "{codigo}");
        assert_eq!(resposta["error"]["code"], codigo);
    }
    assert!(cenario.provedor.received_requests().await.unwrap().is_empty());
    assert_eq!(contar_configs(&pool).await, 0);
}
