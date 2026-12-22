use std::time::Duration;

use application::ia::ErroLlm;
use application::roadmaps::portas::{FalhaGeracao, GeradorLlm, PedidoGeracao, RespostaLlm};
use async_trait::async_trait;
use domain::ia::ProvedorLlm;
use reqwest::Response;
use reqwest::header::{CONTENT_TYPE, RETRY_AFTER};
use serde_json::{Value, json};

use super::http::{UrlsProvedores, cabecalhos_de, erro_de_transporte};
use super::mapeamento_erros::classificar_resposta;

const PRAZO_DA_TENTATIVA: Duration = Duration::from_secs(45);
const LIMITE_DA_RESPOSTA: usize = 1_000_000;

/// O esforço só acompanha o modelo padrão: nem todo modelo que a pessoa informa aceita o campo (ADR-0011).
pub struct PadraoAnthropic {
    pub modelo: String,
    pub esforco: String,
}

impl Default for PadraoAnthropic {
    fn default() -> Self {
        Self {
            modelo: "claude-sonnet-5-5".to_string(),
            esforco: "medium".to_string(),
        }
    }
}

pub struct GeradorHttp {
    urls: UrlsProvedores,
    prazo: Duration,
    padrao_anthropic: PadraoAnthropic,
}

impl GeradorHttp {
    pub fn new() -> Self {
        Self::com_urls(UrlsProvedores::default(), PRAZO_DA_TENTATIVA)
    }

    pub fn com_urls(urls: UrlsProvedores, prazo: Duration) -> Self {
        Self {
            urls,
            prazo,
            padrao_anthropic: PadraoAnthropic::default(),
        }
    }

    /// O EVAL-01 compara modelos e esforços por aqui.
    pub fn com_padrao_anthropic(mut self, padrao: PadraoAnthropic) -> Self {
        self.padrao_anthropic = padrao;
        self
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
            .body(montar_corpo(pedido, &self.padrao_anthropic)?.to_string())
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
    /// Conferidos na documentação de cada provedor em 2026-12-20 (ADR-0011).
    fn modelo_padrao(&self, provedor: ProvedorLlm) -> Option<String> {
        let modelo = match provedor {
            ProvedorLlm::Anthropic => &self.padrao_anthropic.modelo,
            ProvedorLlm::Openai => "gpt-6.2-sol",
            ProvedorLlm::Xai => "grok-4.7",
            ProvedorLlm::OpenaiCompatible => return None,
        };
        Some(modelo.to_string())
    }

    async fn gerar_estruturado(&self, pedido: PedidoGeracao<'_>) -> Result<RespostaLlm, FalhaGeracao> {
        let resposta = self.enviar(&pedido).await.map_err(sem_espera)?;
        let status = resposta.status().as_u16();
        let esperar = ler_retry_after(&resposta);
        let corpo = ler_corpo(resposta).await.map_err(sem_espera)?;

        if let Some(erro) = classificar_resposta(status, &String::from_utf8_lossy(&corpo)) {
            return Err(FalhaGeracao { erro, esperar });
        }
        let corpo: Value =
            serde_json::from_slice(&corpo).map_err(|_| sem_espera(ErroLlm::ProvedorIndisponivel))?;
        Ok(ler_resposta(pedido.provedor, &corpo))
    }
}

fn sem_espera(erro: ErroLlm) -> FalhaGeracao {
    FalhaGeracao { erro, esperar: None }
}

fn montar_corpo(pedido: &PedidoGeracao<'_>, padrao: &PadraoAnthropic) -> Result<Value, ErroLlm> {
    let schema: Value = serde_json::from_str(pedido.schema).map_err(|_| ErroLlm::ProvedorIndisponivel)?;
    if pedido.provedor == ProvedorLlm::Anthropic {
        let mut corpo = json!({
            "model": pedido.modelo,
            "max_tokens": pedido.maximo_tokens,
            "system": pedido.instrucoes,
            "messages": [{ "role": "user", "content": pedido.mensagem }],
            "output_config": { "format": { "type": "json_schema", "schema": schema } },
        });
        if pedido.modelo == padrao.modelo {
            corpo["output_config"]["effort"] = json!(padrao.esforco);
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
        tokens_saida: ler_tokens(corpo, saida),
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
