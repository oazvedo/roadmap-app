#![allow(clippy::unwrap_used)]

#[path = "comum/cenario_bloqueios.rs"]
#[allow(dead_code)]
mod cenario_bloqueios;
#[path = "comum/cenario_ia.rs"]
#[allow(dead_code)]
mod cenario_ia;
mod comum;

use std::time::Duration;

use axum::http::{Method, StatusCode};
use cenario_bloqueios::*;
use cenario_ia::Cenario;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::ResponseTemplate;

fn resposta(texto: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "content": [{ "type": "text", "text": texto }],
        "stop_reason": "end_turn",
        "usage": { "input_tokens": 10, "output_tokens": 20 },
    }))
}

fn bloqueio_na(origem: &str, notas: Value) -> ResponseTemplate {
    let corpo = json!({ "blockers": [{
        "originRef": origem, "severity": "high", "summary": "Você travou",
        "noteRefs": notas, "suggestions": ["Pedir ajuda"],
    }] });
    resposta(&corpo.to_string())
}

/// Pessoa com chave, uma tarefa, uma skill e três notas.
async fn pronta(cenario: &Cenario, pool: &PgPool, email: &str) -> (String, Trilha, Uuid) {
    let cookie = cenario.pessoa(email).await;
    cenario.provedor_responde(ResponseTemplate::new(200)).await;
    cenario
        .salvar(&cookie, cenario_ia::anthropic(cenario_ia::CHAVE))
        .await;
    let trilha = criar_trilha(pool, email).await;
    let tarefa = criar_tarefa(pool, &trilha, 1, "Dar feedback").await;
    criar_skill(pool, &trilha, "Feedback").await;
    for dias_atras in 0..3 {
        criar_nota(pool, &trilha, &format!("Travei ({email})"), dias_atras).await;
    }
    (cookie, trilha, tarefa)
}

async fn analisar(cenario: &Cenario, cookie: &str, chave: Uuid) -> (StatusCode, Value) {
    cenario
        .postar("/blockers/analyses", cookie, &chave.to_string(), Value::Null)
        .await
}

async fn abertos(cenario: &Cenario, cookie: &str) -> Value {
    let (_, _, pagina) = cenario
        .chamar(Method::GET, "/blockers", cookie, Value::Null)
        .await;
    pagina
}

async fn chamadas(cenario: &Cenario) -> Vec<String> {
    let mut corpos = Vec::new();
    for pedido in cenario.provedor.received_requests().await.unwrap() {
        corpos.push(String::from_utf8(pedido.body).unwrap());
    }
    corpos
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_06_7_analisar_de_novo_atualiza_em_vez_de_duplicar(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let (ana, _, tarefa) = pronta(&cenario, &pool, "ana@example.com").await;
    cenario.provedor_responde(bloqueio_na("t1", json!(["n1"]))).await;
    let chave = Uuid::new_v4();

    let primeira = analisar(&cenario, &ana, chave).await;
    let repetida = analisar(&cenario, &ana, chave).await;
    assert_eq!(chamadas(&cenario).await.len(), 1);
    let segunda = analisar(&cenario, &ana, Uuid::new_v4()).await;

    assert_eq!(
        primeira,
        (StatusCode::CREATED, json!({ "opened": 1, "updated": 0 }))
    );
    assert_eq!(repetida, primeira);
    assert_eq!(
        segunda,
        (StatusCode::CREATED, json!({ "opened": 0, "updated": 1 }))
    );
    let pagina = abertos(&cenario, &ana).await;
    assert_eq!(pagina["totalItems"], 1);
    assert_eq!(pagina["items"][0]["origin"]["id"], json!(tarefa));
    assert_eq!(pagina["items"][0]["evidences"].as_array().unwrap().len(), 1);
    let usos: Vec<(String, String)> = sqlx::query_as("SELECT feature, status FROM llm_usage_logs")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(usos, vec![("blocker_detection".to_string(), "ok".to_string()); 2]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_06_1_so_vai_para_a_ia_o_que_e_da_pessoa(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    pronta(&cenario, &pool, "bia@example.com").await;
    let (ana, trilha, tarefa) = pronta(&cenario, &pool, "ana@example.com").await;
    criar_nota(&pool, &trilha, "Nota velha", 14).await;
    sqlx::query(
        "UPDATE tasks SET status = 'in_progress', updated_at = now() - interval '10 days' WHERE id = $1",
    )
    .bind(tarefa)
    .execute(&pool)
    .await
    .unwrap();
    cenario.provedor_responde(bloqueio_na("t1", json!([]))).await;

    let (status, saldo) = analisar(&cenario, &ana, Uuid::new_v4()).await;

    assert_eq!(status, StatusCode::CREATED, "{saldo}");
    let enviado = chamadas(&cenario).await.concat();
    assert!(enviado.contains("Travei (ana@example.com)"));
    assert!(enviado.contains(r#"daysWithoutProgress\":10"#), "{enviado}");
    for de_fora in ["bia@example.com", "Nota velha"] {
        assert!(!enviado.contains(de_fora), "{de_fora}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_06_3_quando_nao_da_para_analisar_nao_ha_chamada(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;

    let poucas_notas = analisar(&cenario, &ana, Uuid::new_v4()).await;
    for _ in 0..3 {
        criar_nota(&pool, &trilha, "x", 0).await;
    }
    let chave = Uuid::new_v4();
    let sem_chave = analisar(&cenario, &ana, chave).await;
    sqlx::query("UPDATE phases SET status = 'proposed'")
        .execute(&pool)
        .await
        .unwrap();
    let sem_roadmap = analisar(&cenario, &ana, chave).await;

    for (resposta, codigo) in [
        (poucas_notas, "not_enough_notes"),
        (sem_chave, "ai_key_required"),
        (sem_roadmap, "no_active_roadmap"),
    ] {
        assert_eq!(resposta.0, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(resposta.1["error"]["code"], codigo);
    }
    assert!(chamadas(&cenario).await.is_empty());
    let sem_cabecalho = cenario.postar("/blockers/analyses", &ana, "x", Value::Null).await;
    assert_eq!(sem_cabecalho.0, StatusCode::BAD_REQUEST);
    assert_eq!(analisar(&cenario, "", chave).await.0, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_06_8_a_falha_mantem_a_lista_e_libera_a_chave(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let (ana, trilha, tarefa) = pronta(&cenario, &pool, "ana@example.com").await;
    criar_bloqueio(&pool, &trilha, NovoBloqueio::na_tarefa(tarefa, "low")).await;
    let antes = abertos(&cenario, &ana).await;
    let chave = Uuid::new_v4();

    cenario.provedor_responde(ResponseTemplate::new(403)).await;
    let recusada = analisar(&cenario, &ana, chave).await;
    cenario.provedor_responde(bloqueio_na("t9", json!(["n1"]))).await;
    let invalida = analisar(&cenario, &ana, chave).await;

    assert_eq!(recusada.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(recusada.1["error"]["code"], "request_refused");
    assert_eq!(invalida.1["error"]["code"], "generation_failed", "{}", invalida.1);
    assert_eq!(chamadas(&cenario).await.len(), 2);
    assert_eq!(abertos(&cenario, &ana).await, antes);
    cenario.provedor_responde(bloqueio_na("s1", json!(["n1"]))).await;
    let depois = analisar(&cenario, &ana, chave).await;
    assert_eq!(depois.1, json!({ "opened": 1, "updated": 0 }));
}

#[sqlx::test(migrations = "../../migrations")]
async fn uma_analise_por_vez_e_a_tarefa_concluida_no_meio_fica_de_fora(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let (ana, _, tarefa) = pronta(&cenario, &pool, "ana@example.com").await;
    let demorada = bloqueio_na("t1", json!(["n1"])).set_delay(Duration::from_secs(2));
    cenario.provedor_responde(demorada).await;
    let concluir = async {
        tokio::time::sleep(Duration::from_secs(1)).await;
        sqlx::query("UPDATE tasks SET status = 'done' WHERE id = $1")
            .bind(tarefa)
            .execute(&pool)
            .await
            .unwrap();
    };

    let (primeira, segunda, ()) = tokio::join!(
        analisar(&cenario, &ana, Uuid::new_v4()),
        analisar(&cenario, &ana, Uuid::new_v4()),
        concluir,
    );

    let (ok, recusada) = if primeira.0 == StatusCode::CREATED {
        (primeira, segunda)
    } else {
        (segunda, primeira)
    };
    assert_eq!(ok, (StatusCode::CREATED, json!({ "opened": 0, "updated": 0 })));
    assert_eq!(recusada.0, StatusCode::CONFLICT, "{}", recusada.1);
    assert_eq!(recusada.1["error"]["code"], "analysis_in_progress");
}
