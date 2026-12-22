use std::time::Duration;

use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::ia::{ChaveApi, ProvedorLlm, UrlBaseLlm};
use domain::roadmaps::Roadmap;
use time::OffsetDateTime;

use crate::compartilhado::ErroRepositorio;
use crate::ia::ErroLlm;

pub struct PedidoGeracao<'a> {
    pub provedor: ProvedorLlm,
    pub url_base: Option<&'a UrlBaseLlm>,
    pub chave: &'a ChaveApi,
    pub modelo: &'a str,
    pub instrucoes: &'a str,
    pub mensagem: &'a str,
    pub schema: &'a str,
    pub maximo_tokens: u32,
}

pub struct RespostaLlm {
    pub texto: String,
    pub tokens_entrada: Option<u32>,
    pub tokens_saida: Option<u32>,
}

pub struct FalhaGeracao {
    pub erro: ErroLlm,
    /// O `Retry-After` do provedor, quando vier.
    pub esperar: Option<Duration>,
}

#[async_trait]
pub trait GeradorLlm: Send + Sync {
    /// Usado quando a pessoa não informou um modelo; `None` quando o provedor não tem padrão (ADR-0011).
    fn modelo_padrao(&self, provedor: ProvedorLlm) -> Option<String>;
    async fn gerar_estruturado(&self, pedido: PedidoGeracao<'_>) -> Result<RespostaLlm, FalhaGeracao>;
}

#[async_trait]
pub trait RepositorioRoadmaps: Send + Sync {
    /// Grava o roadmap inteiro e conclui a chave de idempotência, ou não grava nada.
    async fn salvar(
        &self,
        roadmap: &Roadmap,
        chave: Option<ChaveIdempotencia>,
    ) -> Result<(), ErroRepositorio>;
}

/// Uma chamada ao provedor, sem prompt, resposta nem chave (RNF-15).
pub struct UsoLlm {
    pub usuario_id: UsuarioId,
    pub funcionalidade: &'static str,
    pub provedor: ProvedorLlm,
    pub modelo: String,
    pub versao_prompt: String,
    pub tokens_entrada: Option<u32>,
    pub tokens_saida: Option<u32>,
    pub latencia_ms: u32,
    pub status: &'static str,
    pub criado_em: OffsetDateTime,
}

#[async_trait]
pub trait RegistroUsoLlm: Send + Sync {
    /// Não devolve erro: perder um registro não pode descartar uma geração já paga.
    async fn registrar(&self, uso: UsoLlm);
}

#[async_trait]
pub trait Pausa: Send + Sync {
    async fn esperar(&self, duracao: Duration);
}
