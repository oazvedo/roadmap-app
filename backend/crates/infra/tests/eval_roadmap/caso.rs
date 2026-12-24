use std::path::PathBuf;

use application::roadmaps::casos_de_uso::EntradaGerarRoadmap;
use application::roadmaps::leitura::{DetalhesFase, DetalhesRoadmap, DetalhesSkill, DetalhesTarefa};
use domain::compartilhado::UsuarioId;
use domain::roadmaps::{EntradaPedidoRoadmap, ErroPedidoRoadmap, PedidoRoadmap};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use time::{Date, Duration, OffsetDateTime};
use uuid::Uuid;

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
    /// Presente nos casos que pedem outra versão de uma fase.
    #[serde(rename = "phase")]
    pub fase: Option<FaseDoCaso>,
}

#[derive(Deserialize)]
pub struct FaseDoCaso {
    /// A partir de 1, como na trilha.
    #[serde(rename = "position")]
    pub posicao: usize,
    #[serde(rename = "phases")]
    fases: Vec<FaseExistente>,
    #[serde(rename = "instruction")]
    pub instrucao: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct FaseExistente {
    title: String,
    objective: String,
    estimated_weeks: Option<i16>,
    topics: Vec<String>,
    tasks: Vec<String>,
    skills: Vec<String>,
}

impl Caso {
    /// O roadmap salvo de onde sai a fase a trocar.
    pub fn roadmap_existente(&self, fase: &FaseDoCaso, hoje: Date) -> DetalhesRoadmap {
        let pedido = &self.pedido;
        let mut fases = Vec::new();
        for (posicao, existente) in fase.fases.iter().enumerate() {
            fases.push(existente.para_detalhes(posicao + 1));
        }
        DetalhesRoadmap {
            id: Uuid::new_v4(),
            cargo_atual: pedido.cargo_atual.clone(),
            cargo_alvo: pedido.cargo_alvo.clone(),
            anos_experiencia: pedido.anos_experiencia.map(i16::from),
            stack: pedido.stack.clone(),
            horas_por_semana: pedido.horas_por_semana.map(i16::from),
            prazo: pedido.prazo(hoje),
            objetivos: pedido.objetivos.clone(),
            status: "draft".to_string(),
            criado_em: OffsetDateTime::UNIX_EPOCH,
            fases,
        }
    }
}

impl FaseDoCaso {
    pub fn descrever_fases(&self) -> Value {
        json!(self.fases)
    }

    pub fn total_de_fases(&self) -> usize {
        self.fases.len()
    }
}

impl FaseExistente {
    fn para_detalhes(&self, ordem: usize) -> DetalhesFase {
        let mut tarefas = Vec::new();
        for titulo in &self.tasks {
            tarefas.push(DetalhesTarefa {
                id: Uuid::new_v4(),
                titulo: titulo.clone(),
                tipo: "practice".to_string(),
                obrigatoria: true,
                status: "todo".to_string(),
                origem: None,
            });
        }
        let mut skills = Vec::new();
        for nome in &self.skills {
            skills.push(DetalhesSkill {
                id: Uuid::new_v4(),
                nome: nome.clone(),
                tipo: "hard".to_string(),
                categoria: None,
                status: "not_started".to_string(),
                tarefas: Vec::new(),
            });
        }
        DetalhesFase {
            id: Uuid::new_v4(),
            ordem: i16::try_from(ordem).unwrap(),
            titulo: self.title.clone(),
            objetivo: self.objective.clone(),
            topicos: self.topics.clone(),
            semanas_estimadas: self.estimated_weeks,
            status: "proposed".to_string(),
            atualizada_em: OffsetDateTime::UNIX_EPOCH,
            tarefas,
            skills,
        }
    }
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

pub fn ler_casos(conjunto: &str) -> Vec<Caso> {
    let arquivo = pasta_evals().join(conjunto).join("golden.jsonl");
    let texto = std::fs::read_to_string(arquivo).unwrap();
    let mut casos = Vec::new();
    for linha in texto.lines() {
        casos.push(serde_json::from_str(linha).unwrap());
    }
    casos
}
