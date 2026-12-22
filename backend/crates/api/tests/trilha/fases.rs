use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::cenario_ia::Cenario;
use crate::gravar_roadmap;

pub const ANA: &str = "ana@example.com";

/// Uma pessoa com o próprio roadmap, no estado em que a API o devolveu por último.
pub struct Trilha<'a> {
    pub cenario: &'a Cenario,
    pub cookie: String,
    pub roadmap: Value,
}

impl<'a> Trilha<'a> {
    pub async fn nova(cenario: &'a Cenario, pool: &PgPool, cookie: &str) -> Self {
        let id = gravar_roadmap(pool, ANA).await;
        let rota = format!("/roadmaps/{id}");
        let (_, _, roadmap) = cenario.chamar(Method::GET, &rota, cookie, Value::Null).await;
        Self {
            cenario,
            cookie: cookie.to_string(),
            roadmap,
        }
    }

    pub async fn enviar(&mut self, metodo: Method, rota: &str, corpo: Value) -> (StatusCode, Value) {
        let rota = format!("/roadmaps/{}{rota}", self.roadmap["id"].as_str().unwrap());
        let (status, _, corpo) = self.cenario.chamar(metodo, &rota, &self.cookie, corpo).await;
        if status == StatusCode::OK {
            self.roadmap = corpo.clone();
        }
        (status, corpo["error"]["code"].clone())
    }

    pub async fn na_fase(&mut self, fase: usize, acao: &str, corpo: Value) -> (StatusCode, Value) {
        let id = self.roadmap["phases"][fase]["id"].as_str().unwrap().to_string();
        self.enviar(Method::POST, &format!("/phases/{id}/{acao}"), corpo)
            .await
    }

    pub async fn na_tarefa(&mut self, fase: usize, tarefa: usize, status: &str) -> (StatusCode, Value) {
        let id = self.roadmap["phases"][fase]["tasks"][tarefa]["id"].clone();
        let rota = format!("/tasks/{}/status", id.as_str().unwrap());
        self.enviar(Method::PUT, &rota, json!({ "status": status })).await
    }

    pub fn status_das_fases(&self) -> [&str; 3] {
        [0, 1, 2].map(|fase| self.roadmap["phases"][fase]["status"].as_str().unwrap())
    }
}

pub fn recusa(codigo: &str) -> (StatusCode, Value) {
    (StatusCode::CONFLICT, json!(codigo))
}

pub fn sucesso() -> (StatusCode, Value) {
    (StatusCode::OK, Value::Null)
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_04_1_e_04_2_aceita_em_ordem_e_ativa_o_roadmap(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let cookie = cenario.pessoa(ANA).await;
    let mut trilha = Trilha::nova(&cenario, &pool, &cookie).await;

    let fora_de_ordem = trilha.na_fase(1, "accept", json!({})).await;
    assert_eq!(fora_de_ordem, recusa("previous_phase_not_accepted"));

    assert_eq!(trilha.na_fase(0, "accept", json!({})).await, sucesso());
    assert_eq!(trilha.na_fase(0, "accept", json!({})).await, sucesso());
    assert_eq!(trilha.roadmap["status"], "active");
    assert_eq!(trilha.status_das_fases(), ["accepted", "proposed", "proposed"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_04_5_fase_rejeitada_trava_a_seguinte(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let cookie = cenario.pessoa(ANA).await;
    let mut trilha = Trilha::nova(&cenario, &pool, &cookie).await;
    trilha.na_fase(0, "accept", json!({})).await;

    assert_eq!(trilha.na_fase(1, "reject", Value::Null).await, sucesso());
    assert_eq!(trilha.status_das_fases(), ["accepted", "rejected", "proposed"]);
    assert_eq!(
        trilha.na_fase(2, "accept", json!({})).await,
        recusa("previous_phase_not_accepted")
    );
    assert_eq!(
        trilha.na_fase(0, "reject", Value::Null).await,
        recusa("invalid_phase_status")
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf04_6_conclui_depois_das_tarefas_obrigatorias(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let cookie = cenario.pessoa(ANA).await;
    let mut trilha = Trilha::nova(&cenario, &pool, &cookie).await;
    assert_eq!(
        trilha.na_tarefa(0, 0, "done").await,
        recusa("invalid_phase_status")
    );
    trilha.na_fase(0, "accept", json!({})).await;

    assert_eq!(trilha.na_tarefa(0, 0, "done").await, sucesso());
    assert_eq!(trilha.status_das_fases()[0], "in_progress");
    assert_eq!(
        trilha.na_fase(0, "complete", Value::Null).await,
        recusa("required_tasks_open")
    );
    assert_eq!(trilha.na_tarefa(0, 1, "skipped").await, sucesso());
    assert_eq!(trilha.na_fase(0, "complete", Value::Null).await, sucesso());
    assert_eq!(trilha.status_das_fases()[0], "completed");
    assert_eq!(
        trilha.na_tarefa(0, 0, "todo").await,
        recusa("invalid_phase_status")
    );

    for status in ["in_progress", "outro"] {
        let (codigo_http, codigo) = trilha.na_tarefa(0, 0, status).await;
        assert_eq!(
            (codigo_http, codigo),
            (StatusCode::BAD_REQUEST, json!("validation_error"))
        );
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn aceitar_outro_roadmap_arquiva_o_ativo_so_com_confirmacao(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let cookie = cenario.pessoa(ANA).await;
    let mut antigo = Trilha::nova(&cenario, &pool, &cookie).await;
    antigo.na_fase(0, "accept", json!({})).await;
    let mut novo = Trilha::nova(&cenario, &pool, &cookie).await;

    assert_eq!(
        novo.na_fase(0, "accept", json!({})).await,
        recusa("active_roadmap_exists")
    );
    let confirmado = novo.na_fase(0, "accept", json!({ "archiveActive": true })).await;
    assert_eq!(confirmado, sucesso());
    assert_eq!(novo.roadmap["status"], "active");
    assert_eq!(
        antigo.na_fase(1, "accept", json!({})).await,
        recusa("roadmap_closed")
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf04_1_uma_pessoa_nao_altera_o_roadmap_de_outra(pool: PgPool) {
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa(ANA).await;
    let bia = cenario.pessoa("bia@example.com").await;
    let mut trilha = Trilha::nova(&cenario, &pool, &ana).await;
    let nao_encontrado = |codigo: &str| (StatusCode::NOT_FOUND, json!(codigo));

    trilha.cookie = bia;
    for acao in ["accept", "reject", "complete"] {
        let resposta = trilha.na_fase(0, acao, json!({})).await;
        assert_eq!(resposta, nao_encontrado("roadmap_not_found"), "{acao}");
    }
    assert_eq!(
        trilha.na_tarefa(0, 0, "done").await,
        nao_encontrado("roadmap_not_found")
    );

    trilha.cookie = ana;
    for id in [Uuid::new_v4().to_string(), "nao-e-uuid".to_string()] {
        let fase = trilha
            .enviar(Method::POST, &format!("/phases/{id}/accept"), json!({}))
            .await;
        assert_eq!(fase, nao_encontrado("phase_not_found"));
        let status = json!({ "status": "done" });
        let rota = format!("/tasks/{id}/status");
        let tarefa = trilha.enviar(Method::PUT, &rota, status).await;
        assert_eq!(tarefa, nao_encontrado("task_not_found"));
    }

    trilha.cookie = String::new();
    let sem_sessao = trilha.na_fase(0, "accept", json!({})).await;
    assert_eq!(sem_sessao.0, StatusCode::UNAUTHORIZED);
}
