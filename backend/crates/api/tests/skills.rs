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
use uuid::Uuid;

const INEXISTENTE: &str = "00000000-0000-0000-0000-000000000000";

async fn buscar(cenario: &Cenario, cookie: &str, rota: &str) -> (StatusCode, Value) {
    let (status, _, corpo) = cenario.chamar(Method::GET, rota, cookie, Value::Null).await;
    (status, corpo)
}

fn rota_das_skills(trilha: &Trilha) -> String {
    format!("/roadmaps/{}/phases/{}/skills", trilha.roadmap, trilha.fase)
}

async fn ligar(pool: &PgPool, skill: Uuid, trilha: &Trilha, ordem: i16, status: &str) -> Uuid {
    let tarefa = criar_tarefa(pool, trilha, ordem, "Praticar").await;
    sqlx::query("UPDATE tasks SET status = $2 WHERE id = $1")
        .bind(tarefa)
        .bind(status)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO skill_tasks (skill_id, task_id) VALUES ($1, $2)")
        .bind(skill)
        .bind(tarefa)
        .execute(pool)
        .await
        .unwrap();
    tarefa
}

async fn definir(pool: &PgPool, skill: Uuid, coluna: &str, valor: &str) {
    let consulta = format!("UPDATE skills SET {coluna} = $2 WHERE id = $1");
    sqlx::query(sqlx::AssertSqlSafe(consulta))
        .bind(skill)
        .bind(valor)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_07_1_lista_as_skills_com_status_e_progresso(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let skill = criar_skill(&pool, &trilha, "Code review").await;
    let mut tarefas = Vec::new();
    for (ordem, status) in [(1, "done"), (2, "done"), (3, "done"), (4, "todo"), (5, "skipped")] {
        tarefas.push(ligar(&pool, skill, &trilha, ordem, status).await);
    }

    let (status, pagina) = buscar(&cenario, &ana, &rota_das_skills(&trilha)).await;

    assert_eq!(status, StatusCode::OK, "{pagina}");
    assert_eq!(
        pagina["items"],
        json!([{
            "id": skill,
            "name": "Code review",
            "kind": "hard",
            "category": null,
            "status": "missing",
            "statusSource": "default",
            "suggestedStatus": null,
            "progress": 75,
            "taskIds": tarefas,
            "canUndo": false,
        }])
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_07_6_o_progresso_acompanha_o_status_e_as_tarefas(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let dominada = criar_skill(&pool, &trilha, "A dominada").await;
    definir(&pool, dominada, "status", "mastered").await;
    criar_skill(&pool, &trilha, "B sem tarefas").await;

    let (_, pagina) = buscar(&cenario, &ana, &rota_das_skills(&trilha)).await;

    assert_eq!(pagina["items"][0]["progress"], 100);
    assert_eq!(pagina["items"][1]["progress"], 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn lista_tecnicas_antes_das_comportamentais_por_nome_e_pagina(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    for (nome, tipo) in [
        ("Oratória", "soft"),
        ("sql", "hard"),
        ("Escuta", "soft"),
        ("Rust", "hard"),
    ] {
        let skill = criar_skill(&pool, &trilha, nome).await;
        definir(&pool, skill, "kind", tipo).await;
    }
    let rota = rota_das_skills(&trilha);

    let (_, primeira) = buscar(&cenario, &ana, &format!("{rota}?pageSize=3")).await;
    let (_, segunda) = buscar(&cenario, &ana, &format!("{rota}?page=2&pageSize=3")).await;

    assert_eq!(nomes(&primeira), ["Rust", "sql", "Escuta"]);
    assert_eq!(nomes(&segunda), ["Oratória"]);
    assert_eq!(
        (&segunda["totalItems"], &segunda["totalPages"]),
        (&json!(4), &json!(2))
    );
    let (status, erro) = buscar(&cenario, &ana, &format!("{rota}?pageSize=101")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(erro["error"]["code"], "validation_error");
}

fn nomes(pagina: &Value) -> Vec<&str> {
    let mut nomes = Vec::new();
    for item in pagina["items"].as_array().unwrap() {
        nomes.push(item["name"].as_str().unwrap());
    }
    nomes
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_07_4_o_resumo_conta_a_fase_inteira(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let rota = format!("{}/summary", rota_das_skills(&trilha));
    let (_, vazio) = buscar(&cenario, &ana, &rota).await;
    for ordem in 0..21 {
        let skill = criar_skill(&pool, &trilha, &format!("Skill {ordem}")).await;
        if ordem < 7 {
            definir(&pool, skill, "status", "mastered").await;
        }
    }

    let (status, resumo) = buscar(&cenario, &ana, &rota).await;

    assert_eq!(vazio, json!({ "total": 0, "mastered": 0, "percentage": 0 }));
    assert_eq!(status, StatusCode::OK, "{resumo}");
    assert_eq!(resumo, json!({ "total": 21, "mastered": 7, "percentage": 33 }));
}

#[sqlx::test(migrations = "../../migrations")]
async fn rnf_09_so_le_as_skills_das_proprias_fases(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    cenario.pessoa("ana@example.com").await;
    let bia = cenario.pessoa("bia@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    criar_skill(&pool, &trilha, "Feedback").await;
    let roadmap = trilha.roadmap;

    for rota in [
        rota_das_skills(&trilha),
        format!("/roadmaps/{roadmap}/phases/{INEXISTENTE}/skills"),
        format!("/roadmaps/{roadmap}/phases/abc/skills"),
    ] {
        for alvo in [rota.clone(), format!("{rota}/summary")] {
            let (status, erro) = buscar(&cenario, &bia, &alvo).await;

            assert_eq!(status, StatusCode::NOT_FOUND, "{alvo} {erro}");
            assert_eq!(erro["error"]["code"], "phase_not_found");
        }
    }
    for alvo in [
        rota_das_skills(&trilha),
        format!("{}/summary", rota_das_skills(&trilha)),
    ] {
        assert_eq!(buscar(&cenario, "", &alvo).await.0, StatusCode::UNAUTHORIZED);
    }
}

async fn marcar(cenario: &Cenario, cookie: &str, id: &str, status: &str) -> (StatusCode, Value) {
    let rota = format!("/skills/{id}/status");
    let corpo = json!({ "status": status });
    let (status, _, corpo) = cenario.chamar(Method::PUT, &rota, cookie, corpo).await;
    (status, corpo)
}

async fn desfazer(cenario: &Cenario, cookie: &str, id: &str) -> (StatusCode, Value) {
    let rota = format!("/skills/{id}/status");
    let (status, _, corpo) = cenario.chamar(Method::DELETE, &rota, cookie, Value::Null).await;
    (status, corpo)
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_07_3_marca_o_status_e_desfazer_devolve_o_que_havia(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let skill = criar_skill(&pool, &trilha, "Code review").await;
    definir(&pool, skill, "status", "in_progress").await;
    definir(&pool, skill, "status_source", "evidence").await;
    definir(&pool, skill, "ai_suggested_status", "mastered").await;
    let id = skill.to_string();
    let (_, original) = buscar(&cenario, &ana, &rota_das_skills(&trilha)).await;

    let (status, marcada) = marcar(&cenario, &ana, &id, "mastered").await;
    let repetida = marcar(&cenario, &ana, &id, "mastered").await;
    let desfeita = desfazer(&cenario, &ana, &id).await;
    let desfeita_de_novo = desfazer(&cenario, &ana, &id).await;

    assert_eq!(status, StatusCode::OK, "{marcada}");
    assert_eq!(marcada["status"], "mastered");
    assert_eq!(marcada["statusSource"], "user");
    assert_eq!(marcada["suggestedStatus"], Value::Null);
    assert_eq!(marcada["progress"], 100);
    assert_eq!(marcada["canUndo"], true);
    assert_eq!(repetida, (status, marcada));
    assert_eq!(desfeita, (StatusCode::OK, original["items"][0].clone()));
    assert_eq!(desfeita_de_novo, desfeita);
}

#[sqlx::test(migrations = "../../migrations")]
async fn recusa_fase_proposta_roadmap_arquivado_e_status_invalido(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let id = criar_skill(&pool, &trilha, "Feedback").await.to_string();
    let (status, erro) = marcar(&cenario, &ana, &id, "done").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{erro}");
    assert_eq!(erro["error"]["code"], "validation_error");

    for (mudanca, codigo) in [
        ("UPDATE phases SET status = 'proposed'", "invalid_phase_status"),
        ("UPDATE roadmaps SET status = 'archived'", "roadmap_closed"),
    ] {
        sqlx::query(mudanca).execute(&pool).await.unwrap();
        for (status, erro) in [
            marcar(&cenario, &ana, &id, "mastered").await,
            desfazer(&cenario, &ana, &id).await,
        ] {
            assert_eq!(status, StatusCode::CONFLICT, "{erro}");
            assert_eq!(erro["error"]["code"], codigo);
        }
    }
    let (_, pagina) = buscar(&cenario, &ana, &rota_das_skills(&trilha)).await;
    assert_eq!(pagina["items"][0]["statusSource"], "default");
}

#[sqlx::test(migrations = "../../migrations")]
async fn rnf_09_nao_muda_a_skill_de_outra_pessoa(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let bia = cenario.pessoa("bia@example.com").await;
    let trilha = criar_trilha(&pool, "ana@example.com").await;
    let id = criar_skill(&pool, &trilha, "Feedback").await.to_string();
    let (_, marcada) = marcar(&cenario, &ana, &id, "in_progress").await;

    for alvo in [id.as_str(), "abc", INEXISTENTE] {
        for (status, erro) in [
            marcar(&cenario, &bia, alvo, "mastered").await,
            desfazer(&cenario, &bia, alvo).await,
        ] {
            assert_eq!(status, StatusCode::NOT_FOUND, "{erro}");
            assert_eq!(erro["error"]["code"], "skill_not_found");
        }
    }
    assert_eq!(
        marcar(&cenario, "", &id, "mastered").await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(desfazer(&cenario, "", &id).await.0, StatusCode::UNAUTHORIZED);
    let (_, pagina) = buscar(&cenario, &ana, &rota_das_skills(&trilha)).await;
    assert_eq!(pagina["items"][0], marcada);
}
