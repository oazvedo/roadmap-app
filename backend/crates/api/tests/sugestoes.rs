#![allow(clippy::unwrap_used)]

#[path = "comum/cenario_bloqueios.rs"]
#[allow(dead_code)]
mod cenario_bloqueios;
#[path = "comum/cenario_ia.rs"]
#[allow(dead_code)]
mod cenario_ia;
mod comum;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use cenario_bloqueios::*;
use cenario_ia::Cenario;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

/// Uma pessoa com roadmap ativo e um bloqueio aberto, cuja sugestão é "Pedir ajuda".
struct Preparo {
    cenario: Cenario,
    ana: String,
    trilha: Trilha,
    bloqueio: String,
}

async fn preparar(pool: &PgPool) -> Preparo {
    let cenario = Cenario::new(pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(pool, "ana@example.com").await;
    let tarefa = criar_tarefa(pool, &trilha, 1, "Ler").await;
    let bloqueio = criar_bloqueio(pool, &trilha, NovoBloqueio::na_tarefa(tarefa, "low")).await;
    Preparo {
        cenario,
        ana,
        trilha,
        bloqueio,
    }
}

async fn adicionar(
    preparo: &Preparo,
    cookie: &str,
    sugestao: &str,
    chave: Option<&str>,
) -> (StatusCode, Value) {
    let mut requisicao = Request::post(format!("/blockers/{}/tasks", preparo.bloqueio))
        .header(header::ORIGIN, "http://localhost:5173")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, cookie);
    if let Some(chave) = chave {
        requisicao = requisicao.header("idempotency-key", chave);
    }
    let corpo = Body::from(json!({ "suggestion": sugestao }).to_string());
    let app = preparo.cenario.app.clone();
    let resposta = app.oneshot(requisicao.body(corpo).unwrap()).await.unwrap();
    let status = resposta.status();
    let bytes = resposta.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

fn chave() -> String {
    Uuid::new_v4().to_string()
}

async fn contar_tarefas(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM tasks")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_04_11_a_tarefa_entra_no_fim_da_fase_como_opcional(pool: PgPool) {
    let preparo = preparar(&pool).await;

    let (status, tarefa) = adicionar(&preparo, &preparo.ana, "Pedir ajuda", Some(&chave())).await;

    assert_eq!(status, StatusCode::CREATED, "{tarefa}");
    assert_eq!(
        tarefa,
        json!({
            "id": tarefa["id"], "title": "Pedir ajuda", "type": "other", "isRequired": false,
            "status": "todo", "origin": "blocker"
        })
    );
    let rota = format!("/roadmaps/{}", preparo.trilha.roadmap);
    let (_, _, roadmap) = preparo
        .cenario
        .chamar(Method::GET, &rota, &preparo.ana, Value::Null)
        .await;
    assert_eq!(roadmap["phases"][0]["tasks"][1], tarefa);
    assert_eq!(roadmap["phases"][0]["tasks"][0]["origin"], Value::Null);
    assert_eq!(
        sugestoes(&preparo).await,
        json!([{ "text": "Pedir ajuda", "taskId": tarefa["id"], "removable": true }])
    );
}

async fn sugestoes(preparo: &Preparo) -> Value {
    let (_, _, pagina) = preparo
        .cenario
        .chamar(Method::GET, "/blockers", &preparo.ana, Value::Null)
        .await;
    pagina["items"][0]["suggestions"].clone()
}

#[sqlx::test(migrations = "../../migrations")]
async fn so_e_removivel_a_tarefa_a_fazer_e_sem_notas(pool: PgPool) {
    let preparo = preparar(&pool).await;
    let antes = sugestoes(&preparo).await;
    let (_, tarefa) = adicionar(&preparo, &preparo.ana, "Pedir ajuda", Some(&chave())).await;
    let nota = criar_nota(&pool, &preparo.trilha, "Comecei.", 0).await;

    sqlx::query("INSERT INTO note_tasks (note_id, task_id) VALUES ($1, $2::uuid)")
        .bind(nota)
        .bind(tarefa["id"].as_str().unwrap())
        .execute(&pool)
        .await
        .unwrap();
    let com_nota = sugestoes(&preparo).await;
    sqlx::query("DELETE FROM note_tasks")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE tasks SET status = 'done' WHERE origin = 'blocker'")
        .execute(&pool)
        .await
        .unwrap();
    let concluida = sugestoes(&preparo).await;

    assert_eq!(
        antes,
        json!([{ "text": "Pedir ajuda", "taskId": null, "removable": false }])
    );
    for depois in [com_nota, concluida] {
        assert_eq!(depois[0]["taskId"], tarefa["id"]);
        assert_eq!(depois[0]["removable"], false);
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_04_11_repetir_nao_cria_outra_tarefa(pool: PgPool) {
    let preparo = preparar(&pool).await;
    let primeira = chave();

    let criada = adicionar(&preparo, &preparo.ana, "Pedir ajuda", Some(&primeira)).await;
    let mesma_chave = adicionar(&preparo, &preparo.ana, "Pedir ajuda", Some(&primeira)).await;
    let outra_chave = adicionar(&preparo, &preparo.ana, "Pedir ajuda", Some(&chave())).await;
    let outro_corpo = adicionar(&preparo, &preparo.ana, "Outra", Some(&primeira)).await;
    let sem_chave = adicionar(&preparo, &preparo.ana, "Pedir ajuda", None).await;

    assert_eq!(mesma_chave, criada);
    assert_eq!(outra_chave, criada);
    assert_eq!(outro_corpo.1["error"]["code"], "idempotency_key_reused");
    assert_eq!(sem_chave.0, StatusCode::BAD_REQUEST);
    assert_eq!(contar_tarefas(&pool).await, 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_04_12_recusa_com_a_fase_cheia_ou_sem_fase_atual(pool: PgPool) {
    let preparo = preparar(&pool).await;
    for ordem in 2..=15 {
        criar_tarefa(&pool, &preparo.trilha, ordem, "Ler").await;
    }

    let cheia = adicionar(&preparo, &preparo.ana, "Pedir ajuda", Some(&chave())).await;
    sqlx::query("UPDATE phases SET status = 'proposed'")
        .execute(&pool)
        .await
        .unwrap();
    let sem_fase = adicionar(&preparo, &preparo.ana, "Pedir ajuda", Some(&chave())).await;

    assert_eq!(cheia.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(cheia.1["error"]["code"], "phase_full");
    assert_eq!(sem_fase.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(sem_fase.1["error"]["code"], "no_current_phase");
    assert_eq!(contar_tarefas(&pool).await, 15);
}

#[sqlx::test(migrations = "../../migrations")]
async fn rnf_09_so_vale_a_sugestao_de_um_bloqueio_da_propria_pessoa(pool: PgPool) {
    let preparo = preparar(&pool).await;
    let bia = preparo.cenario.pessoa("bia@example.com").await;
    criar_trilha(&pool, "bia@example.com").await;

    let de_outra = adicionar(&preparo, &bia, "Pedir ajuda", Some(&chave())).await;
    let inventada = adicionar(&preparo, &preparo.ana, "Inventada", Some(&chave())).await;

    assert_eq!(de_outra.0, StatusCode::NOT_FOUND);
    assert_eq!(de_outra.1["error"]["code"], "blocker_not_found");
    assert_eq!(inventada.0, StatusCode::NOT_FOUND);
    assert_eq!(inventada.1["error"]["code"], "suggestion_not_found");
    assert_eq!(contar_tarefas(&pool).await, 1);
}

async fn desfazer(preparo: &Preparo, cookie: &str, tarefa: &Value) -> (StatusCode, Value) {
    let rota = format!(
        "/blockers/{}/tasks/{}",
        preparo.bloqueio,
        tarefa["id"].as_str().unwrap()
    );
    let (status, _, corpo) = preparo
        .cenario
        .chamar(Method::DELETE, &rota, cookie, Value::Null)
        .await;
    (status, corpo)
}

#[sqlx::test(migrations = "../../migrations")]
async fn desfazer_tira_a_tarefa_e_repetir_nao_e_erro(pool: PgPool) {
    let preparo = preparar(&pool).await;
    let (_, tarefa) = adicionar(&preparo, &preparo.ana, "Pedir ajuda", Some(&chave())).await;

    let primeira = desfazer(&preparo, &preparo.ana, &tarefa).await;
    let repetida = desfazer(&preparo, &preparo.ana, &tarefa).await;

    assert_eq!(primeira.0, StatusCode::NO_CONTENT);
    assert_eq!(repetida.0, StatusCode::NO_CONTENT);
    assert_eq!(contar_tarefas(&pool).await, 1);
    assert_eq!(sugestoes(&preparo).await[0]["taskId"], Value::Null);
}

#[sqlx::test(migrations = "../../migrations")]
async fn desfazer_mantem_a_tarefa_em_uso(pool: PgPool) {
    let preparo = preparar(&pool).await;
    let (_, tarefa) = adicionar(&preparo, &preparo.ana, "Pedir ajuda", Some(&chave())).await;
    sqlx::query("UPDATE tasks SET status = 'in_progress' WHERE origin = 'blocker'")
        .execute(&pool)
        .await
        .unwrap();

    let resposta = desfazer(&preparo, &preparo.ana, &tarefa).await;

    assert_eq!(resposta.0, StatusCode::CONFLICT);
    assert_eq!(resposta.1["error"]["code"], "task_in_use");
    assert_eq!(contar_tarefas(&pool).await, 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn rnf_09_outra_pessoa_nao_desfaz(pool: PgPool) {
    let preparo = preparar(&pool).await;
    let bia = preparo.cenario.pessoa("bia@example.com").await;
    let (_, tarefa) = adicionar(&preparo, &preparo.ana, "Pedir ajuda", Some(&chave())).await;

    let resposta = desfazer(&preparo, &bia, &tarefa).await;

    assert_eq!(resposta.0, StatusCode::NOT_FOUND);
    assert_eq!(contar_tarefas(&pool).await, 2);
}
