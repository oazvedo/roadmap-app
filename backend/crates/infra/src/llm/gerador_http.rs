use std::time::Duration;

use application::ia::ErroLlm;
use application::roadmaps::politica_tentativas::DURACAO_MAXIMA_DA_TENTATIVA;
use application::roadmaps::portas::{FalhaGeracao, GeradorLlm, PedidoGeracao, RespostaLlm};
use async_trait::async_trait;
use domain::ia::ProvedorLlm;
use reqwest::Response;
use reqwest::header::{CONTENT_TYPE, RETRY_AFTER};
use serde_json::{Value, json};

use super::http::{UrlsProvedores, cabecalhos_de, erro_de_transporte};
use super::mapeamento_erros::classificar_resposta;

const PRAZO_DA_TENTATIVA: Duration = DURACAO_MAXIMA_DA_TENTATIVA;
const LIMITE_DA_RESPOSTA: usize = 1_000_000;

/// O esforço só acompanha o modelo padrão: nem todo modelo que a pessoa informa aceita o campo (ADR-0011).
#[derive(Clone)]
pub struct ModeloPadrao {
    pub modelo: String,
    pub esforco: Option<String>,
}

impl ModeloPadrao {
    pub fn novo(modelo: &str, esforco: Option<&str>) -> Self {
        Self {
            modelo: modelo.to_string(),
            esforco: esforco.map(str::to_string),
        }
    }

    /// Conferidos na documentação de cada provedor em 2026-12-22.
    pub fn do_provedor(provedor: ProvedorLlm) -> Option<Self> {
        match provedor {
            ProvedorLlm::Anthropic => Some(Self::novo("claude-sonnet-5-5", Some("medium"))),
            ProvedorLlm::Openai => Some(Self::novo("gpt-6.2-sol", None)),
            ProvedorLlm::Xai => Some(Self::novo("grok-4.7", Some("low"))),
            ProvedorLlm::OpenaiCompatible => None,
        }
    }
}

pub struct GeradorHttp {
    urls: UrlsProvedores,
    prazo: Duration,
    padrao_trocado: Option<(ProvedorLlm, ModeloPadrao)>,
}

impl GeradorHttp {
    pub fn new() -> Self {
        Self::com_urls(UrlsProvedores::default(), PRAZO_DA_TENTATIVA)
    }

    pub fn com_urls(urls: UrlsProvedores, prazo: Duration) -> Self {
        Self {
            urls,
            prazo,
            padrao_trocado: None,
        }
    }

    /// O EVAL-01 compara modelos e esforços por aqui.
    pub fn com_padrao(mut self, provedor: ProvedorLlm, padrao: ModeloPadrao) -> Self {
        self.padrao_trocado = Some((provedor, padrao));
        self
    }

    fn padrao(&self, provedor: ProvedorLlm) -> Option<ModeloPadrao> {
        match &self.padrao_trocado {
            Some((trocado, padrao)) if *trocado == provedor => Some(padrao.clone()),
            _ => ModeloPadrao::do_provedor(provedor),
        }
    }

    fn esforco(&self, pedido: &PedidoGeracao<'_>) -> Option<String> {
        let padrao = self.padrao(pedido.provedor)?;
        if padrao.modelo != pedido.modelo {
            return None;
        }
        padrao.esforco
    }

    async fn enviar(&self, pedido: &PedidoGeracao<'_>) -> Result<Response, ErroLlm> {
        let cabecalhos = cabecalhos_de(pedido.provedor, pedido.chave)?;
        let caminho = match pedido.provedor {
            ProvedorLlm::Anthropic => "messages",
            _ => "chat/completions",
        };
        let (cliente, url) = self
            .urls
            .destino(pedido.provedor, pedido.url_base, caminho, self.prazo)
            .await?;
        cliente
            .post(url)
            .headers(cabecalhos)
            .header(CONTENT_TYPE, "application/json")
            .body(montar_corpo(pedido, self.esforco(pedido))?.to_string())
            .send()
            .await
            .map_err(erro_de_transporte)
    }
}

impl Default for GeradorHttp {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl GeradorLlm for GeradorHttp {
    fn modelo_padrao(&self, provedor: ProvedorLlm) -> Option<String> {
        self.padrao(provedor).map(|padrao| padrao.modelo)
    }

    async fn gerar_estruturado(&self, pedido: PedidoGeracao<'_>) -> Result<RespostaLlm, FalhaGeracao> {
        let resposta = self.enviar(&pedido).await.map_err(sem_espera)?;
        let status = resposta.status().as_u16();
        let esperar = ler_retry_after(&resposta);
        let corpo = ler_corpo(resposta).await.map_err(sem_espera)?;

        if let Some(erro) = classificar_falha(status, &String::from_utf8_lossy(&corpo)) {
            return Err(FalhaGeracao { erro, esperar });
        }
        let corpo: Value =
            serde_json::from_slice(&corpo).map_err(|_| sem_espera(ErroLlm::ProvedorIndisponivel))?;
        Ok(ler_resposta(pedido.provedor, &corpo))
    }
}

/// Na geração, 403 também é recusa do conteúdo: não prova que a chave é inválida (RNF-14).
fn classificar_falha(status: u16, corpo: &str) -> Option<ErroLlm> {
    if status == 403 {
        return Some(ErroLlm::PedidoRecusado);
    }
    classificar_resposta(status, corpo)
}

fn sem_espera(erro: ErroLlm) -> FalhaGeracao {
    FalhaGeracao { erro, esperar: None }
}

fn montar_corpo(pedido: &PedidoGeracao<'_>, esforco: Option<String>) -> Result<Value, ErroLlm> {
    let schema: Value = serde_json::from_str(pedido.schema).map_err(|_| ErroLlm::ProvedorIndisponivel)?;
    if pedido.provedor == ProvedorLlm::Anthropic {
        let mut corpo = json!({
            "model": pedido.modelo,
            "max_tokens": pedido.maximo_tokens,
            "system": pedido.instrucoes,
            "messages": [{ "role": "user", "content": pedido.mensagem }],
            "output_config": { "format": { "type": "json_schema", "schema": schema } },
        });
        if let Some(esforco) = esforco {
            corpo["output_config"]["effort"] = json!(esforco);
        }
        return Ok(corpo);
    }
    let mut corpo = json!({
        "model": pedido.modelo,
        "messages": [
            { "role": "system", "content": pedido.instrucoes },
            { "role": "user", "content": pedido.mensagem },
        ],
        "response_format": {
            "type": "json_schema",
            "json_schema": { "name": "resposta", "strict": true, "schema": schema },
        },
    });
    // Gateways compatíveis costumam conhecer só o nome antigo do limite.
    let limite = match pedido.provedor {
        ProvedorLlm::OpenaiCompatible => "max_tokens",
        _ => "max_completion_tokens",
    };
    corpo[limite] = json!(pedido.maximo_tokens);
    if let Some(esforco) = esforco {
        corpo["reasoning_effort"] = json!(esforco);
    }
    Ok(corpo)
}

/// Recusa, corte ou texto ausente viram texto vazio, que o parser trata como saída inválida.
fn ler_resposta(provedor: ProvedorLlm, corpo: &Value) -> RespostaLlm {
    let (mut texto, entrada, saida) = if provedor == ProvedorLlm::Anthropic {
        let mut texto = String::new();
        for bloco in corpo["content"].as_array().into_iter().flatten() {
            if bloco["type"] == "text" {
                texto.push_str(bloco["text"].as_str().unwrap_or_default());
            }
        }
        (texto, "input_tokens", "output_tokens")
    } else {
        let texto = corpo["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or_default();
        (texto.to_string(), "prompt_tokens", "completion_tokens")
    };

    if !terminou_normalmente(provedor, corpo) {
        texto.clear();
    }
    RespostaLlm {
        texto,
        tokens_entrada: ler_tokens(corpo, entrada),
        tokens_saida: ler_tokens_de_saida(provedor, corpo, saida),
    }
}

/// Sem o campo, vale o texto: alguns gateways compatíveis não informam o motivo.
fn terminou_normalmente(provedor: ProvedorLlm, corpo: &Value) -> bool {
    let (motivo, esperado) = if provedor == ProvedorLlm::Anthropic {
        (&corpo["stop_reason"], "end_turn")
    } else {
        (&corpo["choices"][0]["finish_reason"], "stop")
    };
    motivo.is_null() || motivo == esperado
}

/// A xAI cobra o raciocínio, mas o deixa fora de `completion_tokens`; ele só aparece no total.
fn ler_tokens_de_saida(provedor: ProvedorLlm, corpo: &Value, campo: &str) -> Option<u32> {
    let saida = ler_tokens(corpo, campo)?;
    if provedor != ProvedorLlm::Xai {
        return Some(saida);
    }
    let raciocinio = corpo["usage"]["completion_tokens_details"]["reasoning_tokens"].as_u64();
    let raciocinio = u32::try_from(raciocinio.unwrap_or(0)).ok()?;
    Some(saida.saturating_add(raciocinio))
}

fn ler_tokens(corpo: &Value, campo: &str) -> Option<u32> {
    let tokens = corpo["usage"][campo].as_u64()?;
    u32::try_from(tokens).ok()
}

fn ler_retry_after(resposta: &Response) -> Option<Duration> {
    let segundos = resposta.headers().get(RETRY_AFTER)?.to_str().ok()?;
    segundos.parse().ok().map(Duration::from_secs)
}

/// Lê aos pedaços para um servidor informado pela pessoa não encher a memória.
async fn ler_corpo(mut resposta: Response) -> Result<Vec<u8>, ErroLlm> {
    let mut corpo = Vec::new();
    while let Some(pedaco) = resposta.chunk().await.map_err(erro_de_transporte)? {
        corpo.extend_from_slice(&pedaco);
        if corpo.len() > LIMITE_DA_RESPOSTA {
            return Err(ErroLlm::ProvedorIndisponivel);
        }
    }
    Ok(corpo)
}
