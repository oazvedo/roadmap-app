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
async fn lista_por_data_e_criacao_decrescentes_em_paginas(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let mut esperadas = Vec::new();
    for data in ["2026-12-20", "2026-12-18", "2026-12-20"] {
        let (_, criada) = criar(&cenario, &ana, &chave_nova(), nota("x", data)).await;
        esperadas.push(criada["id"].clone());
    }

    let (status, primeira) = listar(&cenario, &ana, "?pageSize=2").await;
    let (_, segunda) = listar(&cenario, &ana, "?page=2&pageSize=2").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(primeira["items"][0]["id"], esperadas[2]);
    assert_eq!(primeira["items"][1]["id"], esperadas[0]);
    assert_eq!(segunda["items"][0]["id"], esperadas[1]);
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

/// Roadmap em rascunho com as tarefas "Ler" e "Praticar".
async fn criar_tarefas(pool: &PgPool, email: &str) -> [String; 2] {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "WITH roadmap AS (
            INSERT INTO roadmaps (id, user_id, target_role, current_job_role, prompt_version,
                provider, model, created_at, updated_at)
            SELECT gen_random_uuid(), id, 'Tech Lead', 'Dev', 'v2', 'xai', 'm', now(), now()
            FROM users WHERE email = $1
            RETURNING id
         ), fase AS (
            INSERT INTO phases (id, roadmap_id, order_index, title, objective, generated_by,
                created_at, updated_at)
            SELECT gen_random_uuid(), id, 1, 'Fase', 'Objetivo', 'ai', now(), now() FROM roadmap
            RETURNING id
         )
         INSERT INTO tasks (id, phase_id, order_index, title, type, created_at, updated_at)
         SELECT gen_random_uuid(), fase.id, t.ordem, t.titulo, 'study', now(), now()
         FROM fase, (VALUES (1, 'Ler'), (2, 'Praticar')) AS t (ordem, titulo)
         RETURNING id",
    )
    .bind(email)
    .fetch_all(pool)
    .await
    .unwrap();
    [ids[0].to_string(), ids[1].to_string()]
}

fn nota_ligada(tarefas: &[&str]) -> Value {
    json!({ "content": "x", "noteDate": "2026-12-20", "taskIds": tarefas })
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_05_2_liga_a_nota_as_tarefas_e_filtra_por_tarefa(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let [ler, praticar] = criar_tarefas(&pool, "ana@example.com").await;
    let chave = chave_nova();
    let corpo = nota_ligada(&[&praticar, &ler, &praticar]);

    let (status, criada) = criar(&cenario, &ana, &chave, corpo.clone()).await;
    let (_, repetida) = criar(&cenario, &ana, &chave, corpo).await;
    criar(&cenario, &ana, &chave_nova(), nota("solta", "2026-12-20")).await;
    let (_, da_tarefa) = listar(&cenario, &ana, &format!("?taskId={ler}&pageSize=1")).await;

    assert_eq!(status, StatusCode::CREATED, "{criada}");
    let esperadas = json!([{ "id": ler, "title": "Ler" }, { "id": praticar, "title": "Praticar" }]);
    assert_eq!(criada["tasks"], esperadas);
    assert_eq!(repetida, criada);
    assert_eq!(da_tarefa["items"], json!([criada]));
    assert_eq!(da_tarefa["totalItems"], 1);
    assert_eq!(listar(&cenario, &ana, "").await.1["totalItems"], 2);
    let (status, erro) = listar(&cenario, &ana, "?taskId=abc").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(erro["error"]["code"], "validation_error");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_05_3_recusa_tarefa_inexistente_ou_de_outra_pessoa(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    cenario.pessoa("bia@example.com").await;
    let [da_ana, _] = criar_tarefas(&pool, "ana@example.com").await;
    let [da_bia, _] = criar_tarefas(&pool, "bia@example.com").await;

    for alheia in [da_bia, chave_nova()] {
        let corpo = nota_ligada(&[&da_ana, &alheia]);
        let criacao = criar(&cenario, &ana, &chave_nova(), corpo).await;
        let filtro = listar(&cenario, &ana, &format!("?taskId={alheia}")).await;

        for (status, erro) in [criacao, filtro] {
            assert_eq!(status, StatusCode::NOT_FOUND, "{erro}");
            assert_eq!(erro["error"]["code"], "task_not_found");
        }
    }
    assert_eq!(listar(&cenario, &ana, "").await.1["totalItems"], 0);
}

async fn editar(cenario: &Cenario, cookie: &str, id: &str, corpo: Value) -> (StatusCode, Value) {
    let rota = format!("/notes/{id}");
    let (status, _, corpo) = cenario.chamar(Method::PUT, &rota, cookie, corpo).await;
    (status, corpo)
}

async fn excluir(cenario: &Cenario, cookie: &str, id: &str) -> (StatusCode, Value) {
    let rota = format!("/notes/{id}");
    let (status, _, corpo) = cenario.chamar(Method::DELETE, &rota, cookie, Value::Null).await;
    (status, corpo)
}

#[sqlx::test(migrations = "../../migrations")]
async fn edita_o_texto_a_data_e_as_tarefas(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let [ler, praticar] = criar_tarefas(&pool, "ana@example.com").await;
    let (_, criada) = criar(&cenario, &ana, &chave_nova(), nota_ligada(&[&ler])).await;
    let id = criada["id"].as_str().unwrap();
    // Tarefa dispensada depois de ligada continua aceita na edição.
    sqlx::query("UPDATE tasks SET status = 'skipped'")
        .execute(&pool)
        .await
        .unwrap();

    let corpo = json!({ "content": " y ", "noteDate": "2026-12-19", "taskIds": [ler, praticar] });
    let (status, editada) = editar(&cenario, &ana, id, corpo.clone()).await;
    let (repetido, outra_vez) = editar(&cenario, &ana, id, corpo).await;

    assert_eq!((status, repetido), (StatusCode::OK, StatusCode::OK), "{editada}");
    assert_eq!(editada["content"], "y");
    assert_eq!(editada["noteDate"], "2026-12-19");
    assert_eq!(editada["createdAt"], criada["createdAt"]);
    assert_ne!(editada["updatedAt"], criada["updatedAt"]);
    assert_eq!(editada["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(outra_vez["tasks"], editada["tasks"]);
    let (_, sem_tarefa) = editar(&cenario, &ana, id, nota_ligada(&[])).await;
    assert_eq!(sem_tarefa["tasks"], json!([]));
    assert_eq!(listar(&cenario, &ana, "").await.1["items"], json!([sem_tarefa]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn edicao_recusada_nao_muda_a_nota(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    cenario.pessoa("bia@example.com").await;
    let [ler, _] = criar_tarefas(&pool, "ana@example.com").await;
    let [da_bia, _] = criar_tarefas(&pool, "bia@example.com").await;
    let (_, criada) = criar(&cenario, &ana, &chave_nova(), nota_ligada(&[&ler])).await;
    let id = criada["id"].as_str().unwrap();
    let futura = (OffsetDateTime::now_utc().date() + Duration::days(2)).to_string();

    for corpo in [
        json!({ "content": " ", "noteDate": "2026-12-20", "taskIds": [] }),
        json!({ "content": "a".repeat(5001), "noteDate": "2026-12-20", "taskIds": [] }),
        json!({ "content": "y", "noteDate": futura, "taskIds": [] }),
        json!({ "content": "y", "noteDate": "20/12/2026", "taskIds": [] }),
        nota("y", "2026-12-20"),
    ] {
        let (status, erro) = editar(&cenario, &ana, id, corpo.clone()).await;

        assert_eq!(status, StatusCode::BAD_REQUEST, "{corpo}");
        assert_eq!(erro["error"]["code"], "validation_error");
    }
    for alheia in [da_bia, chave_nova()] {
        let (status, erro) = editar(&cenario, &ana, id, nota_ligada(&[&alheia])).await;

        assert_eq!(status, StatusCode::NOT_FOUND, "{erro}");
        assert_eq!(erro["error"]["code"], "task_not_found");
    }
    assert_eq!(listar(&cenario, &ana, "").await.1["items"], json!([criada]));
}

#[sqlx::test(migrations = "../../migrations")]
async fn exclui_a_nota_e_aceita_a_repeticao(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let [ler, _] = criar_tarefas(&pool, "ana@example.com").await;
    let (_, criada) = criar(&cenario, &ana, &chave_nova(), nota_ligada(&[&ler])).await;
    let id = criada["id"].as_str().unwrap();

    for _ in 0..2 {
        assert_eq!(excluir(&cenario, &ana, id).await.0, StatusCode::NO_CONTENT);
    }

    assert_eq!(listar(&cenario, &ana, "").await.1["totalItems"], 0);
    let (status, erro) = editar(&cenario, &ana, id, nota_ligada(&[])).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(erro["error"]["code"], "note_not_found");
}

#[sqlx::test(migrations = "../../migrations")]
async fn rnf_09_nao_edita_nem_exclui_a_nota_de_outra_pessoa(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let bia = cenario.pessoa("bia@example.com").await;
    let (_, criada) = criar(&cenario, &ana, &chave_nova(), nota("x", "2026-12-20")).await;
    let id = criada["id"].as_str().unwrap();

    let edicao = editar(&cenario, &bia, id, nota_ligada(&[])).await;
    let exclusao = excluir(&cenario, &bia, id).await;
    let id_invalido = excluir(&cenario, &bia, "abc").await;

    for (status, erro) in [edicao, exclusao, id_invalido] {
        assert_eq!(status, StatusCode::NOT_FOUND, "{erro}");
        assert_eq!(erro["error"]["code"], "note_not_found");
    }
    assert_eq!(excluir(&cenario, "", id).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(listar(&cenario, &ana, "").await.1["items"], json!([criada]));
}
