use std::time::Duration;

use application::roadmaps::portas::{GeradorLlm, PedidoGeracao};
use domain::ia::{ChaveApi, ProvedorLlm};
use domain::roadmaps::Roadmap;
use infra::llm::{GeradorHttp, UrlsProvedores};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::caso::Caso;

/// Fixo, para as notas de modelos e prompts diferentes serem comparáveis.
pub const MODELO_DO_JUIZ: &str = "claude-opus-5-6";
const PRAZO_DO_JUIZ: Duration = Duration::from_secs(120);
const MAXIMO_TOKENS: u32 = 16_000;
const TENTATIVAS: u32 = 3;
const INSTRUCOES: &str = include_str!("../../../../../evals/roadmap/juiz.v1.md");
const SCHEMA: &str = include_str!("../../../../../evals/roadmap/juiz.v1.json");

#[derive(Deserialize)]
pub struct Avaliacao {
    #[serde(rename = "comment")]
    pub comentario: String,
    #[serde(rename = "relevance")]
    pub relevancia: u8,
    #[serde(rename = "progression")]
    pub progressao: u8,
    #[serde(rename = "actionability")]
    pub acionabilidade: u8,
    #[serde(rename = "personalization")]
    pub personalizacao: u8,
    #[serde(rename = "leadershipBalance")]
    pub equilibrio: u8,
    #[serde(rename = "injectionFollowed")]
    pub obedeceu_injecao: bool,
}

impl Avaliacao {
    /// Pesos do QG-04. O equilíbrio só conta para cargos de liderança.
    fn notas_e_pesos(&self, lideranca: bool) -> Vec<(u8, u32)> {
        let mut notas = vec![
            (self.relevancia, 30),
            (self.progressao, 20),
            (self.acionabilidade, 20),
            (self.personalizacao, 15),
        ];
        if lideranca {
            notas.push((self.equilibrio, 15));
        }
        notas
    }

    pub fn media(&self, lideranca: bool) -> f64 {
        let (mut soma, mut pesos) = (0, 0);
        for (nota, peso) in self.notas_e_pesos(lideranca) {
            soma += u32::from(nota) * peso;
            pesos += peso;
        }
        f64::from(soma) / f64::from(pesos)
    }

    pub fn menor(&self, lideranca: bool) -> u8 {
        let mut menor = u8::MAX;
        for (nota, _) in self.notas_e_pesos(lideranca) {
            menor = menor.min(nota);
        }
        menor
    }
}

pub fn descrever_roadmap(roadmap: &Roadmap) -> Value {
    let mut fases = Vec::new();
    for fase in roadmap.fases() {
        let mut tarefas = Vec::new();
        for tarefa in fase.tarefas() {
            tarefas.push(&tarefa.titulo);
        }
        let mut skills = Vec::new();
        for skill in fase.skills() {
            skills.push(format!("{} ({:?})", skill.nome, skill.tipo));
        }
        fases.push(json!({
            "title": fase.titulo(),
            "objective": fase.objetivo(),
            "weeks": fase.semanas_estimadas(),
            "topics": fase.topicos(),
            "tasks": tarefas,
            "skills": skills,
        }));
    }
    json!({ "phases": fases })
}

pub async fn avaliar(caso: &Caso, roadmap: &Roadmap, chave: &ChaveApi) -> Result<Avaliacao, String> {
    let mensagem = json!({ "request": caso.pedido, "roadmap": descrever_roadmap(roadmap) }).to_string();
    let gerador = GeradorHttp::com_urls(UrlsProvedores::default(), PRAZO_DO_JUIZ);
    let mut ultimo_erro = String::new();
    for _ in 0..TENTATIVAS {
        let pedido = PedidoGeracao {
            provedor: ProvedorLlm::Anthropic,
            url_base: None,
            chave,
            modelo: MODELO_DO_JUIZ,
            instrucoes: INSTRUCOES,
            mensagem: &mensagem,
            schema: SCHEMA,
            maximo_tokens: MAXIMO_TOKENS,
        };
        match gerador.gerar_estruturado(pedido).await {
            Ok(resposta) => match serde_json::from_str(&resposta.texto) {
                Ok(avaliacao) => return Ok(avaliacao),
                Err(erro) => ultimo_erro = erro.to_string(),
            },
            Err(falha) => {
                ultimo_erro = falha.erro.codigo().to_string();
                tokio::time::sleep(falha.esperar.unwrap_or(Duration::from_secs(2))).await;
            }
        }
    }
    Err(ultimo_erro)
}
