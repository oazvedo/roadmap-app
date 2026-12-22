use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::cenario_ia::Cenario;
use crate::fases::{ANA, Trilha, recusa, sucesso};

impl Trilha<'_> {
    async fn editar(&mut self, fase: usize, sufixo: &str, corpo: Value) -> (StatusCode, Value) {
        let id = self.roadmap["phases"][fase]["id"].as_str().unwrap().to_string();
        self.enviar(Method::PUT, &format!("/phases/{id}{sufixo}"), corpo)
            .await
    }

    async fn ordenar(&mut self, fases: &[usize]) -> (StatusCode, Value) {
        let mut ids = Vec::new();
        for fase in fases {
            ids.push(self.roadmap["phases"][*fase]["id"].clone());
        }
        self.enviar(Method::PUT, "/phases/order", json!({ "phaseIds": ids }))
            .await
    }
}

/// Mantém a segunda tarefa e a primeira skill da fase, e cria uma de cada.
fn conteudo(fase: &Value) -> Value {
    json!({
        "updatedAt": fase["updatedAt"], "title": "Minha versão", "objective": "Outro",
        "estimatedWeeks": 2, "topics": ["a"],
        "tasks": [
            { "id": null, "title": "nova", "type": "practice", "isRequired": false },
            { "id": fase["tasks"][1]["id"], "title": "t2 revista", "type": "project", "isRequired": true },
        ],
        "skills": [
            { "id": fase["skills"][0]["id"], "name": "s1", "kind": "hard", "category": null, "tasks": [0, 1] },
            { "name": "s9", "kind": "soft", "category": "process" },
        ],
    })
}

fn invalido() -> (StatusCode, Value) {
    (StatusCode::BAD_REQUEST, json!("validation_error"))
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf04_2_editar_preserva_o_que_foi_mantido(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let cookie = cenario.pessoa(ANA).await;
    let mut trilha = Trilha::nova(&cenario, &pool, &cookie).await;
    trilha.na_fase(0, "accept", json!({})).await;
    trilha.na_tarefa(0, 1, "done").await;
    let antes = trilha.roadmap["phases"][0].clone();

    assert_eq!(trilha.editar(0, "", conteudo(&antes)).await, sucesso());

    let fase = &trilha.roadmap["phases"][0];
    assert_eq!(
        (&fase["title"], &fase["status"]),
        (&json!("Minha versão"), &json!("in_progress"))
    );
    let tarefas = fase["tasks"].as_array().unwrap();
    assert_eq!(tarefas.len(), 2);
    assert_eq!(tarefas[0]["status"], "todo");
    assert_eq!(
        (&tarefas[1]["id"], &tarefas[1]["status"]),
        (&antes["tasks"][1]["id"], &json!("done"))
    );
    assert_eq!(fase["skills"][0]["id"], antes["skills"][0]["id"]);
    assert_eq!(
        fase["skills"][0]["taskIds"],
        json!([tarefas[0]["id"], tarefas[1]["id"]])
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf04_3_a_segunda_aba_recebe_phase_changed(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let cookie = cenario.pessoa(ANA).await;
    let mut trilha = Trilha::nova(&cenario, &pool, &cookie).await;
    let antes = trilha.roadmap["phases"][0].clone();

    assert_eq!(trilha.editar(0, "", conteudo(&antes)).await, sucesso());
    assert_eq!(
        trilha.editar(0, "", conteudo(&antes)).await,
        recusa("phase_changed")
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn recusa_conteudo_invalido(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let cookie = cenario.pessoa(ANA).await;
    let mut trilha = Trilha::nova(&cenario, &pool, &cookie).await;
    let fase = trilha.roadmap["phases"][0].clone();
    let de_outra_fase = trilha.roadmap["phases"][1]["tasks"][0]["id"].clone();

    for (caminho, valor) in [
        ("/title", json!(" ")),
        ("/topics", json!([])),
        ("/tasks/0/type", json!("outro")),
        ("/tasks/0/id", de_outra_fase),
        ("/skills/0/tasks", json!([9])),
        ("/skills/0/category", json!("outra")),
        ("/updatedAt", json!("ontem")),
    ] {
        let mut corpo = conteudo(&fase);
        *corpo.pointer_mut(caminho).unwrap() = valor;
        assert_eq!(trilha.editar(0, "", corpo).await, invalido(), "{caminho}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn escreve_a_propria_fase_no_lugar_da_rejeitada(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let cookie = cenario.pessoa(ANA).await;
    let mut trilha = Trilha::nova(&cenario, &pool, &cookie).await;
    let corpo = conteudo(&trilha.roadmap["phases"][0]);
    assert_eq!(
        trilha.editar(0, "/manual", corpo.clone()).await,
        recusa("invalid_phase_status")
    );
    trilha.na_fase(0, "reject", Value::Null).await;

    assert_eq!(trilha.editar(0, "/manual", corpo).await, sucesso());

    assert_eq!(trilha.status_das_fases()[0], "proposed");
    let autor: String = sqlx::query_scalar("SELECT generated_by FROM phases WHERE title = 'Minha versão'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(autor, "user");
}

#[sqlx::test(migrations = "../../migrations")]
async fn reordena_so_as_fases_ainda_nao_aceitas(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let cookie = cenario.pessoa(ANA).await;
    let mut trilha = Trilha::nova(&cenario, &pool, &cookie).await;
    trilha.na_fase(0, "accept", json!({})).await;
    let terceira = trilha.roadmap["phases"][2]["id"].clone();

    assert_eq!(trilha.ordenar(&[2, 1, 0]).await, invalido());
    assert_eq!(trilha.ordenar(&[2]).await, invalido());
    assert_eq!(trilha.ordenar(&[2, 1]).await, sucesso());

    let fase = &trilha.roadmap["phases"][1];
    assert_eq!((&fase["id"], &fase["order"]), (&terceira, &json!(2)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf04_1_uma_pessoa_nao_edita_o_roadmap_de_outra(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa(ANA).await;
    let bia = cenario.pessoa("bia@example.com").await;
    let mut trilha = Trilha::nova(&cenario, &pool, &ana).await;
    let corpo = conteudo(&trilha.roadmap["phases"][0]);
    let nao_encontrado = (StatusCode::NOT_FOUND, json!("roadmap_not_found"));

    trilha.cookie = bia;
    assert_eq!(trilha.editar(0, "", corpo.clone()).await, nao_encontrado);
    assert_eq!(trilha.editar(0, "/manual", corpo).await, nao_encontrado);
    assert_eq!(trilha.ordenar(&[0, 1, 2]).await, nao_encontrado);
}
