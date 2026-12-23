#![allow(clippy::unwrap_used)]

#[path = "comum/cenario_bloqueios.rs"]
#[allow(dead_code)]
mod cenario_bloqueios;
#[path = "comum/cenario_ia.rs"]
#[allow(dead_code)]
mod cenario_ia;
mod comum;

use axum::http::{Method, StatusCode};
use cenario_bloqueios::*;
use cenario_ia::Cenario;
use serde_json::{Value, json};
use sqlx::PgPool;

async fn listar(cenario: &Cenario, cookie: &str, consulta: &str) -> (StatusCode, Value) {
    let rota = format!("/blockers{consulta}");
    let (status, _, corpo) = cenario.chamar(Method::GET, &rota, cookie, Value::Null).await;
    (status, corpo)
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_06_2_devolve_a_origem_as_evidencias_e_as_sugestoes(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let skill = criar_skill(&pool, &trilha, "Feedback").await;
    let antiga = criar_nota(&pool, &trilha, "Travei de novo.", 2).await;
    let longa = criar_nota(&pool, &trilha, &"a".repeat(200), 1).await;
    let novo = NovoBloqueio {
        tarefa: None,
        skill: Some(skill),
        severidade: "medium",
        notas: vec![antiga, longa],
    };
    let id = criar_bloqueio(&pool, &trilha, novo).await;

    let (status, pagina) = listar(&cenario, &ana, "").await;

    assert_eq!(status, StatusCode::OK, "{pagina}");
    let item = &pagina["items"][0];
    assert_eq!(item["id"], id);
    assert_eq!(item["severity"], "medium");
    assert_eq!(item["status"], "open");
    assert_eq!(item["summary"], "Travou");
    assert_eq!(
        item["origin"],
        json!({ "type": "skill", "id": skill, "name": "Feedback" })
    );
    assert_eq!(item["evidences"][0]["noteId"], json!(longa));
    assert_eq!(item["evidences"][0]["excerpt"], format!("{}…", "a".repeat(160)));
    assert_eq!(item["evidences"][1]["excerpt"], "Travei de novo.");
    assert_eq!(item["evidences"][1]["noteDate"].as_str().unwrap().len(), 10);
    assert_eq!(
        item["suggestions"],
        json!([{ "text": "Pedir ajuda", "taskId": null }])
    );
    assert!(item["detectedAt"].is_string());
    assert_eq!(item["resolvedAt"], Value::Null);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_06_5_ordena_por_severidade_e_data_e_pagina(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let mut criados = Vec::new();
    for (ordem, severidade) in ["low", "high", "medium", "high"].into_iter().enumerate() {
        let tarefa = criar_tarefa(&pool, &trilha, ordem as i16 + 1, severidade).await;
        let novo = NovoBloqueio::na_tarefa(tarefa, severidade);
        criados.push(criar_bloqueio(&pool, &trilha, novo).await);
    }

    let (_, primeira) = listar(&cenario, &ana, "?pageSize=3").await;
    let (_, segunda) = listar(&cenario, &ana, "?page=2&pageSize=3&status=open").await;

    assert_eq!(ids(&primeira), [&criados[3], &criados[1], &criados[2]]);
    assert_eq!(ids(&segunda), [&criados[0]]);
    assert_eq!(
        (&segunda["totalItems"], &segunda["totalPages"]),
        (&json!(4), &json!(2))
    );
    for consulta in ["?status=dismissed", "?pageSize=101"] {
        let (status, erro) = listar(&cenario, &ana, consulta).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{consulta}");
        assert_eq!(erro["error"]["code"], "validation_error");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn rnf_09_cada_pessoa_so_ve_os_proprios_bloqueios(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    cenario.pessoa("ana@example.com").await;
    let bia = cenario.pessoa("bia@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let tarefa = criar_tarefa(&pool, &trilha, 1, "Ler").await;
    criar_bloqueio(&pool, &trilha, NovoBloqueio::na_tarefa(tarefa, "low")).await;

    let (_, da_bia) = listar(&cenario, &bia, "").await;

    assert_eq!(da_bia["totalItems"], 0);
    assert_eq!(listar(&cenario, "", "").await.0, StatusCode::UNAUTHORIZED);
}
