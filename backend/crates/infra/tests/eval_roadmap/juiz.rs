use std::time::Duration;

use application::roadmaps::portas::{GeradorLlm, PedidoGeracao};
use domain::ia::{ChaveApi, ProvedorLlm};
use domain::roadmaps::{Fase, Roadmap};
use infra::llm::{GeradorHttp, ModeloPadrao, UrlsProvedores};
use serde::Deserialize;
use serde_json::{Value, json};

const ESFORCO_DO_JUIZ: &str = "high";
const PRAZO_DO_JUIZ: Duration = Duration::from_secs(120);
const MAXIMO_TOKENS: u32 = 16_000;
const TENTATIVAS: u32 = 3;
pub const JUIZ_DO_ROADMAP: &str = include_str!("../../../../../evals/roadmap/juiz.v1.md");
pub const JUIZ_DA_FASE: &str = include_str!("../../../../../evals/fase/juiz.v1.md");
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

/// Fixo por provedor, para as notas de modelos e prompts diferentes serem comparáveis.
pub fn modelo_do_juiz(provedor: ProvedorLlm) -> &'static str {
    match provedor {
        ProvedorLlm::Xai => "grok-4.7",
        ProvedorLlm::Anthropic => "claude-opus-5-6",
        ProvedorLlm::Openai | ProvedorLlm::OpenaiCompatible => {
            panic!("o EVAL-01 só tem juiz para xai e anthropic")
        }
    }
}

pub fn descrever_roadmap(roadmap: &Roadmap) -> Value {
    let mut fases = Vec::new();
    for fase in roadmap.fases() {
        fases.push(descrever_fase(fase));
    }
    json!({ "phases": fases })
}

pub fn descrever_fase(fase: &Fase) -> Value {
    let mut tarefas = Vec::new();
    for tarefa in fase.tarefas() {
        tarefas.push(&tarefa.titulo);
    }
    let mut skills = Vec::new();
    for skill in fase.skills() {
        skills.push(format!("{} ({:?})", skill.nome, skill.tipo));
    }
    json!({
        "title": fase.titulo(),
        "objective": fase.objetivo(),
        "weeks": fase.semanas_estimadas(),
        "topics": fase.topicos(),
        "tasks": tarefas,
        "skills": skills,
    })
}

pub async fn avaliar(
    instrucoes: &str,
    mensagem: &Value,
    provedor: ProvedorLlm,
    chave: &ChaveApi,
) -> Result<Avaliacao, String> {
    let mensagem = mensagem.to_string();
    let modelo = modelo_do_juiz(provedor);
    let gerador = GeradorHttp::com_urls(UrlsProvedores::default(), PRAZO_DO_JUIZ)
        .com_padrao(provedor, ModeloPadrao::novo(modelo, Some(ESFORCO_DO_JUIZ)));
    let mut ultimo_erro = String::new();
    for _ in 0..TENTATIVAS {
        let pedido = PedidoGeracao {
            provedor,
            url_base: None,
            chave,
            modelo,
            instrucoes,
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
