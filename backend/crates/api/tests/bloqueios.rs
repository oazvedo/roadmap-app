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
use wiremock::ResponseTemplate;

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
        json!([{ "text": "Pedir ajuda", "taskId": null, "removable": false }])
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

async fn resolver(cenario: &Cenario, cookie: &str, id: &str) -> (StatusCode, Value) {
    let rota = format!("/blockers/{id}/resolve");
    let (status, _, corpo) = cenario.chamar(Method::POST, &rota, cookie, Value::Null).await;
    (status, corpo)
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_06_6_resolver_muda_de_lista_e_repetir_nao_muda_nada(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let tarefa = criar_tarefa(&pool, &trilha, 1, "Ler").await;
    let id = criar_bloqueio(&pool, &trilha, NovoBloqueio::na_tarefa(tarefa, "high")).await;

    let (status, resolvido) = resolver(&cenario, &ana, &id).await;
    let repetido = resolver(&cenario, &ana, &id).await;

    assert_eq!(status, StatusCode::OK, "{resolvido}");
    assert_eq!(resolvido["status"], "resolved");
    assert!(resolvido["resolvedAt"].is_string());
    assert_eq!(repetido, (status, resolvido.clone()));
    assert_eq!(listar(&cenario, &ana, "").await.1["totalItems"], 0);
    let (_, resolvidos) = listar(&cenario, &ana, "?status=resolved").await;
    assert_eq!(resolvidos["items"], json!([resolvido]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn rnf_09_nao_resolve_o_bloqueio_de_outra_pessoa(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let bia = cenario.pessoa("bia@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let tarefa = criar_tarefa(&pool, &trilha, 1, "Ler").await;
    let id = criar_bloqueio(&pool, &trilha, NovoBloqueio::na_tarefa(tarefa, "low")).await;

    for alvo in [id.as_str(), "abc", "00000000-0000-0000-0000-000000000000"] {
        let (status, erro) = resolver(&cenario, &bia, alvo).await;

        assert_eq!(status, StatusCode::NOT_FOUND, "{erro}");
        assert_eq!(erro["error"]["code"], "blocker_not_found");
    }
    assert_eq!(resolver(&cenario, "", &id).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(listar(&cenario, &ana, "").await.1["totalItems"], 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn concluir_a_tarefa_resolve_o_bloqueio_dela(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let ler = criar_tarefa(&pool, &trilha, 1, "Ler").await;
    let praticar = criar_tarefa(&pool, &trilha, 2, "Praticar").await;
    let de_ler = criar_bloqueio(&pool, &trilha, NovoBloqueio::na_tarefa(ler, "low")).await;
    let de_praticar = criar_bloqueio(&pool, &trilha, NovoBloqueio::na_tarefa(praticar, "low")).await;

    for (tarefa, status) in [(praticar, "skipped"), (ler, "done")] {
        let rota = format!("/roadmaps/{}/tasks/{tarefa}/status", trilha.roadmap);
        let corpo = json!({ "status": status });
        let (resposta, _, erro) = cenario.chamar(Method::PUT, &rota, &ana, corpo).await;
        assert!(resposta.is_success(), "{erro}");
    }

    let (_, abertos) = listar(&cenario, &ana, "").await;
    let (_, resolvidos) = listar(&cenario, &ana, "?status=resolved").await;
    assert_eq!(ids(&abertos), [&de_praticar]);
    assert_eq!(ids(&resolvidos), [&de_ler]);
}

async fn resumir(cenario: &Cenario, cookie: &str) -> Value {
    let (status, _, resumo) = cenario
        .chamar(Method::GET, "/blockers/summary", cookie, Value::Null)
        .await;
    assert_eq!(status, StatusCode::OK, "{resumo}");
    resumo
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_06_9_o_resumo_diz_o_que_falta_para_analisar(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    criar_tarefa(&pool, &trilha, 1, "Ler").await;
    for dias_atras in [0, 13, 14] {
        criar_nota(&pool, &trilha, "x", dias_atras).await;
    }

    let poucas_notas = resumir(&cenario, &ana).await;
    criar_nota(&pool, &trilha, "x", 1).await;
    let sem_chave = resumir(&cenario, &ana).await;
    cenario.provedor_responde(ResponseTemplate::new(200)).await;
    cenario
        .salvar(&ana, cenario_ia::anthropic(cenario_ia::CHAVE))
        .await;
    let pronto = resumir(&cenario, &ana).await;
    sqlx::query("UPDATE llm_provider_configs SET status = 'invalid'")
        .execute(&pool)
        .await
        .unwrap();
    let chave_recusada = resumir(&cenario, &ana).await;
    sqlx::query("UPDATE phases SET status = 'proposed'")
        .execute(&pool)
        .await
        .unwrap();
    let sem_fase_atual = resumir(&cenario, &ana).await;

    assert_eq!(poucas_notas["unavailableReason"], "not_enough_notes");
    assert_eq!(poucas_notas["notesInPeriod"], 2);
    assert_eq!(sem_chave["unavailableReason"], "ai_key_required");
    assert_eq!(
        pronto,
        json!({
            "openTotal": 0, "resolvedTotal": 0, "periodDays": 14, "notesInPeriod": 3,
            "currentPhaseTasks": 1, "unavailableReason": null
        })
    );
    assert_eq!(chave_recusada["unavailableReason"], "ai_key_required");
    assert_eq!(sem_fase_atual["unavailableReason"], "no_active_roadmap");
    assert_eq!(sem_fase_atual["currentPhaseTasks"], 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn rnf_09_o_resumo_so_conta_o_que_e_da_pessoa(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let bia = cenario.pessoa("bia@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let ler = criar_tarefa(&pool, &trilha, 1, "Ler").await;
    let praticar = criar_tarefa(&pool, &trilha, 2, "Praticar").await;
    criar_nota(&pool, &trilha, "x", 0).await;
    criar_bloqueio(&pool, &trilha, NovoBloqueio::na_tarefa(ler, "low")).await;
    let id = criar_bloqueio(&pool, &trilha, NovoBloqueio::na_tarefa(praticar, "low")).await;
    resolver(&cenario, &ana, &id).await;

    let da_ana = resumir(&cenario, &ana).await;
    let da_bia = resumir(&cenario, &bia).await;

    assert_eq!(
        (&da_ana["openTotal"], &da_ana["resolvedTotal"]),
        (&json!(1), &json!(1))
    );
    for campo in ["openTotal", "resolvedTotal", "notesInPeriod", "currentPhaseTasks"] {
        assert_eq!(da_bia[campo], 0, "{campo}");
    }
    assert_eq!(da_bia["unavailableReason"], "not_enough_notes");
}
