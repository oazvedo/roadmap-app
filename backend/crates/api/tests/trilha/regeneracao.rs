use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::ResponseTemplate;

use crate::cenario_ia::Cenario;
use crate::fases::{ANA, Trilha, recusa};

const CHAVE_XAI: &str = "xai-FALSAabcdefghijklmnop7f3a";

fn fase_da_ia() -> ResponseTemplate {
    let tarefa = json!({ "title": "Tarefa nova", "type": "practice", "required": true });
    let texto = json!({
        "title": "Outra versão", "objective": "Objetivo", "estimatedWeeks": 3, "topics": ["a", "b", "c"],
        "tasks": [tarefa, tarefa, tarefa],
        "skills": [
            { "name": "s1", "kind": "hard", "category": null, "tasks": [2] },
            { "name": "s2", "kind": "hard", "category": null, "tasks": [] },
            { "name": "s3", "kind": "soft", "category": null, "tasks": [] },
        ],
    });
    ResponseTemplate::new(200).set_body_json(json!({
        "choices": [{ "message": { "content": texto.to_string() } }],
        "usage": { "prompt_tokens": 7, "completion_tokens": 9 },
    }))
}

async fn com_chave_de_ia(cenario: &Cenario) -> String {
    let cookie = cenario.pessoa(ANA).await;
    cenario.provedor_responde(ResponseTemplate::new(200)).await;
    let corpo = json!({ "provider": "xai", "apiKey": CHAVE_XAI });
    assert_eq!(cenario.salvar(&cookie, corpo).await.0, StatusCode::OK);
    cookie
}

async fn regenerar(trilha: &Trilha<'_>, fase: usize, chave: Uuid, instrucao: &str) -> (StatusCode, Value) {
    let roadmap = trilha.roadmap["id"].as_str().unwrap();
    let id = trilha.roadmap["phases"][fase]["id"].as_str().unwrap();
    let requisicao = Request::post(format!("/roadmaps/{roadmap}/phases/{id}/regenerate"))
        .header(header::ORIGIN, "http://localhost:5173")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &trilha.cookie)
        .header("idempotency-key", chave.to_string())
        .body(Body::from(json!({ "instructions": instrucao }).to_string()))
        .unwrap();
    let resposta = trilha.cenario.app.clone().oneshot(requisicao).await.unwrap();
    let status = resposta.status();
    let bytes = resposta.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

async fn chamadas(cenario: &Cenario) -> usize {
    cenario.provedor.received_requests().await.unwrap().len()
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_04_4_troca_so_a_fase_pedida_e_ca_rf04_5_nao_repete_a_chamada(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let cookie = com_chave_de_ia(&cenario).await;
    let trilha = Trilha::nova(&cenario, &pool, &cookie).await;
    cenario.provedor_responde(fase_da_ia()).await;
    let chave = Uuid::new_v4();

    let (status, primeira) = regenerar(&trilha, 1, chave, "mais prática").await;
    let (_, repetida) = regenerar(&trilha, 1, chave, "mais prática").await;

    assert_eq!(status, StatusCode::OK);
    let fase = &primeira["phases"][1];
    assert_eq!(fase["title"], "Outra versão");
    assert_eq!(fase["id"], trilha.roadmap["phases"][1]["id"]);
    assert_eq!(fase["skills"][0]["taskIds"], json!([fase["tasks"][2]["id"]]));
    for outra in [0, 2] {
        assert_eq!(primeira["phases"][outra], trilha.roadmap["phases"][outra]);
    }
    assert_eq!(primeira, repetida);
    assert_eq!(chamadas(&cenario).await, 1);
    let uso: String = sqlx::query_scalar("SELECT feature FROM llm_usage_logs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(uso, "phase_regeneration");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf04_4_a_falha_mantem_a_fase_e_libera_a_chave(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let cookie = com_chave_de_ia(&cenario).await;
    let mut trilha = Trilha::nova(&cenario, &pool, &cookie).await;
    trilha.na_fase(0, "reject", Value::Null).await;
    cenario.provedor_responde(ResponseTemplate::new(401)).await;
    let chave = Uuid::new_v4();

    let (status, _) = regenerar(&trilha, 0, chave, "").await;
    let rota = format!("/roadmaps/{}", trilha.roadmap["id"].as_str().unwrap());
    let depois = cenario
        .chamar(axum::http::Method::GET, &rota, &cookie, Value::Null)
        .await
        .2;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(depois, trilha.roadmap);

    cenario.provedor_responde(fase_da_ia()).await;
    let (status, roadmap) = regenerar(&trilha, 0, chave, "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(roadmap["phases"][0]["status"], "proposed");
}

#[sqlx::test(migrations = "../../migrations")]
async fn recusa_fase_aceita_instrucao_longa_e_roadmap_de_outra_pessoa(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let cookie = com_chave_de_ia(&cenario).await;
    let mut trilha = Trilha::nova(&cenario, &pool, &cookie).await;
    trilha.na_fase(0, "accept", json!({})).await;
    cenario.provedor_responde(fase_da_ia()).await;

    let (status, corpo) = regenerar(&trilha, 0, Uuid::new_v4(), "").await;
    assert_eq!(
        (status, corpo["error"]["code"].clone()),
        recusa("invalid_phase_status")
    );
    let (status, _) = regenerar(&trilha, 1, Uuid::new_v4(), &"a".repeat(501)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    trilha.cookie = cenario.pessoa("bia@example.com").await;
    let (status, corpo) = regenerar(&trilha, 1, Uuid::new_v4(), "").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(corpo["error"]["code"], "roadmap_not_found");
    assert_eq!(chamadas(&cenario).await, 0);
}
