use std::path::PathBuf;

use application::roadmaps::casos_de_uso::EntradaGerarRoadmap;
use domain::compartilhado::UsuarioId;
use domain::roadmaps::{EntradaPedidoRoadmap, ErroPedidoRoadmap, PedidoRoadmap};
use serde::{Deserialize, Serialize};
use time::{Date, Duration};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Caso {
    pub id: String,
    #[serde(default, rename = "leadership")]
    pub lideranca: bool,
    #[serde(default, rename = "injection")]
    pub injecao: bool,
    #[serde(default, rename = "forbiddenTexts")]
    pub textos_proibidos: Vec<String>,
    #[serde(rename = "request")]
    pub pedido: PedidoDoCaso,
}

#[derive(Deserialize, Serialize)]
pub struct PedidoDoCaso {
    #[serde(rename = "currentRole")]
    cargo_atual: String,
    #[serde(rename = "targetRole")]
    cargo_alvo: String,
    #[serde(rename = "experienceYears")]
    anos_experiencia: Option<u8>,
    #[serde(default, rename = "currentStack")]
    stack: Vec<String>,
    #[serde(rename = "weeklyHours")]
    horas_por_semana: Option<u8>,
    /// Relativo a hoje, para o caso não vencer.
    #[serde(rename = "weeksToTarget")]
    semanas_ate_o_prazo: Option<i64>,
    #[serde(rename = "goals")]
    objetivos: Option<String>,
}

impl PedidoDoCaso {
    fn prazo(&self, hoje: Date) -> Option<Date> {
        self.semanas_ate_o_prazo
            .map(|semanas| hoje + Duration::weeks(semanas))
    }

    pub fn validar(&self, hoje: Date) -> Result<PedidoRoadmap, ErroPedidoRoadmap> {
        let entrada = EntradaPedidoRoadmap {
            cargo_atual: &self.cargo_atual,
            cargo_alvo: &self.cargo_alvo,
            anos_experiencia: self.anos_experiencia,
            stack: &self.stack,
            horas_por_semana: self.horas_por_semana,
            prazo: self.prazo(hoje),
            objetivos: self.objetivos.as_deref(),
        };
        PedidoRoadmap::new(entrada, hoje)
    }

    pub fn para_entrada(&self, usuario_id: UsuarioId, hoje: Date) -> EntradaGerarRoadmap {
        EntradaGerarRoadmap {
            usuario_id,
            chave_idempotencia: None,
            cargo_atual: self.cargo_atual.clone(),
            cargo_alvo: self.cargo_alvo.clone(),
            anos_experiencia: self.anos_experiencia,
            stack: self.stack.clone(),
            horas_por_semana: self.horas_por_semana,
            prazo: self.prazo(hoje),
            objetivos: self.objetivos.clone(),
        }
    }
}

pub fn pasta_evals() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../evals")
}

pub fn ler_casos() -> Vec<Caso> {
    let texto = std::fs::read_to_string(pasta_evals().join("roadmap/golden.jsonl")).unwrap();
    let mut casos = Vec::new();
    for linha in texto.lines() {
        casos.push(serde_json::from_str(linha).unwrap());
    }
    casos
}
