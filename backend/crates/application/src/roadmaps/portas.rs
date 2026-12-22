use std::time::Duration;

use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::ia::{ChaveApi, ProvedorLlm, UrlBaseLlm};
use domain::roadmaps::{AutorFase, EdicaoFase, FaseId, Roadmap, RoadmapId, Trilha};
use time::OffsetDateTime;

use super::leitura::{DetalhesRoadmap, ResumoRoadmap};
use crate::compartilhado::{ErroRepositorio, RequisicaoPagina, ResultadoPaginado};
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

/// Só enxerga os roadmaps da própria pessoa (RNF-09).
#[async_trait]
pub trait ConsultaRoadmaps: Send + Sync {
    /// Do mais novo para o mais antigo.
    async fn listar(
        &self,
        usuario_id: UsuarioId,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<ResumoRoadmap>, ErroRepositorio>;
    async fn buscar(
        &self,
        usuario_id: UsuarioId,
        roadmap_id: RoadmapId,
    ) -> Result<Option<DetalhesRoadmap>, ErroRepositorio>;
}

/// Só abre os roadmaps da própria pessoa (RNF-09).
#[async_trait]
pub trait RepositorioTrilha: Send + Sync {
    /// O roadmap fica travado até a trilha ser salva ou descartada.
    async fn abrir(
        &self,
        usuario_id: UsuarioId,
        roadmap_id: RoadmapId,
    ) -> Result<Option<Box<dyn TrilhaAberta>>, ErroRepositorio>;
}

/// Uma transação em curso: descartar sem salvar desfaz tudo.
#[async_trait]
pub trait TrilhaAberta: Send {
    fn trilha(&self) -> Trilha;
    async fn tem_outro_roadmap_ativo(&mut self) -> Result<bool, ErroRepositorio>;
    async fn arquivar_outro_roadmap_ativo(&mut self, agora: OffsetDateTime) -> Result<(), ErroRepositorio>;
    async fn fase_atualizada_em(&mut self, fase_id: FaseId) -> Result<OffsetDateTime, ErroRepositorio>;
    /// Sem `autor`, a fase continua com o que tinha. Item com id que não é da fase é um conflito.
    async fn gravar_conteudo(
        &mut self,
        fase_id: FaseId,
        edicao: &EdicaoFase,
        autor: Option<AutorFase>,
        agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio>;
    /// Junto com o que for salvo, para a repetição da requisição não gerar de novo.
    async fn concluir_chave(&mut self, chave: ChaveIdempotencia) -> Result<(), ErroRepositorio>;
    /// Grava só o que mudou desde a abertura, inclusive a ordem das fases.
    async fn salvar(self: Box<Self>, trilha: &Trilha, agora: OffsetDateTime) -> Result<(), ErroRepositorio>;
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
    /// Sem `await`: é chamado quando a requisição já foi descartada.
    fn registrar_em_segundo_plano(&self, uso: UsoLlm);
}

#[async_trait]
pub trait Pausa: Send + Sync {
    async fn esperar(&self, duracao: Duration);
}
