#![allow(clippy::unwrap_used)]

#[path = "comum/cenario_ia.rs"]
#[allow(dead_code)]
mod cenario_ia;
mod comum;

use axum::http::{Method, StatusCode};
use cenario_ia::Cenario;
use serde_json::{Value, json};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

async fn criar(cenario: &Cenario, cookie: &str, chave: &str, corpo: Value) -> (StatusCode, Value) {
    cenario.postar("/notes", cookie, chave, corpo).await
}

async fn listar(cenario: &Cenario, cookie: &str, consulta: &str) -> (StatusCode, Value) {
    let rota = format!("/notes{consulta}");
    let (status, _, corpo) = cenario.chamar(Method::GET, &rota, cookie, Value::Null).await;
    (status, corpo)
}

fn nota(conteudo: &str, data: &str) -> Value {
    json!({ "content": conteudo, "noteDate": data })
}

fn chave_nova() -> String {
    Uuid::new_v4().to_string()
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_05_1_cria_a_nota_e_devolve_o_contrato(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;

    let corpo = nota("  Estudei filas.  ", "2026-12-20");
    let (status, criada) = criar(&cenario, &ana, &chave_nova(), corpo).await;

    assert_eq!(status, StatusCode::CREATED, "{criada}");
    assert_eq!(criada["content"], "Estudei filas.");
    assert_eq!(criada["noteDate"], "2026-12-20");
    assert_eq!(criada["tasks"], json!([]));
    assert_eq!(criada["createdAt"], criada["updatedAt"]);
    assert_eq!(listar(&cenario, &ana, "").await.1["items"], json!([criada]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn recusa_conteudo_e_data_invalidos(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let futura = (OffsetDateTime::now_utc().date() + Duration::days(2)).to_string();

    for corpo in [
        nota("   ", "2026-12-20"),
        nota(&"a".repeat(5001), "2026-12-20"),
        nota("x", &futura),
        nota("x", "20/12/2026"),
        nota("x", "2026-355"),
        json!({ "content": "x" }),
    ] {
        let (status, erro) = criar(&cenario, &ana, &chave_nova(), corpo.clone()).await;

        assert_eq!(status, StatusCode::BAD_REQUEST, "{corpo}");
        assert_eq!(erro["error"]["code"], "validation_error");
    }
    let (sem_chave, _) = criar(&cenario, &ana, "nao-e-uuid", nota("x", "2026-12-20")).await;
    assert_eq!(sem_chave, StatusCode::BAD_REQUEST);
    assert_eq!(listar(&cenario, &ana, "").await.1["totalItems"], 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn repetir_com_a_mesma_chave_nao_cria_outra_nota(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let chave = chave_nova();

    let primeira = criar(&cenario, &ana, &chave, nota("x", "2026-12-20")).await;
    let repetida = criar(&cenario, &ana, &chave, nota("x", "2026-12-20")).await;
    let (status, erro) = criar(&cenario, &ana, &chave, nota("outra", "2026-12-20")).await;

    assert_eq!(primeira.0, StatusCode::CREATED);
    assert_eq!(repetida, primeira);
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(erro["error"]["code"], "idempotency_key_reused");
    assert_eq!(listar(&cenario, &ana, "").await.1["totalItems"], 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn depois_de_uma_falha_a_chave_fica_livre(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let chave = chave_nova();

    let falha = criar(&cenario, &ana, &chave, nota(" ", "2026-12-20")).await;
    let sucesso = criar(&cenario, &ana, &chave, nota("x", "2026-12-20")).await;

    assert_eq!(falha.0, StatusCode::BAD_REQUEST);
    assert_eq!(sucesso.0, StatusCode::CREATED);
}

#[sqlx::test(migrations = "../../migrations")]
async fn lista_por_data_e_id_decrescentes_em_paginas(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let mut esperadas = Vec::new();
    for data in ["2026-12-20", "2026-12-18", "2026-12-20"] {
        let (_, criada) = criar(&cenario, &ana, &chave_nova(), nota("x", data)).await;
        esperadas.push((data, criada["id"].as_str().unwrap().to_string()));
    }
    esperadas.sort();
    esperadas.reverse();

    let (status, primeira) = listar(&cenario, &ana, "?pageSize=2").await;
    let (_, segunda) = listar(&cenario, &ana, "?page=2&pageSize=2").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(primeira["items"][0]["id"], esperadas[0].1);
    assert_eq!(primeira["items"][1]["id"], esperadas[1].1);
    assert_eq!(segunda["items"][0]["id"], esperadas[2].1);
    assert_eq!(
        (&segunda["totalItems"], &segunda["totalPages"]),
        (&json!(3), &json!(2))
    );
    let (invalida, _) = listar(&cenario, &ana, "?pageSize=101").await;
    assert_eq!(invalida, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "../../migrations")]
async fn rnf_09_cada_pessoa_so_ve_as_proprias_notas(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let bia = cenario.pessoa("bia@example.com").await;
    let chave = chave_nova();
    criar(&cenario, &ana, &chave, nota("da ana", "2026-12-20")).await;

    let (_, antes) = listar(&cenario, &bia, "").await;
    let (status, da_bia) = criar(&cenario, &bia, &chave, nota("da bia", "2026-12-20")).await;

    assert_eq!(antes["totalItems"], 0);
    assert_eq!(
        (status, &da_bia["content"]),
        (StatusCode::CREATED, &json!("da bia"))
    );
    assert_eq!(listar(&cenario, &ana, "").await.1["totalItems"], 1);
    assert_eq!(listar(&cenario, "", "").await.0, StatusCode::UNAUTHORIZED);
}
