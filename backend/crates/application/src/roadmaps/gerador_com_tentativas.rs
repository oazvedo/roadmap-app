use std::sync::Arc;
use std::time::Duration;

use domain::compartilhado::UsuarioId;
use domain::ia::StatusConfigLlm;
use domain::roadmaps::OrigemGeracao;
use time::OffsetDateTime;

use super::ErroSaida;
use super::politica_tentativas::{RepeticoesPorFalha, cabe_outra_tentativa};
use super::portas::*;
use crate::compartilhado::{ErroAplicacao, Relogio};
use crate::ia::ErroLlm;
use crate::ia::casos_de_uso::{ChaveParaUso, ObterChaveParaUso};
use crate::ia::portas::RepositorioConfigsLlm;

const MAXIMO_TOKENS: u32 = 16_000;

pub struct PromptLlm {
    pub versao: String,
    pub instrucoes: String,
    pub schema: String,
}

pub struct DependenciasGerador {
    pub chaves: Arc<ObterChaveParaUso>,
    pub configs: Arc<dyn RepositorioConfigsLlm>,
    pub gerador: Arc<dyn GeradorLlm>,
    pub usos: Arc<dyn RegistroUsoLlm>,
    pub relogio: Arc<dyn Relogio>,
    pub pausa: Arc<dyn Pausa>,
}

/// Chama o provedor com a chave da pessoa, repete o que a política permite e registra cada uso.
pub struct GeradorComTentativas {
    dependencias: DependenciasGerador,
}

pub struct PedidoComTentativas<'a> {
    pub usuario_id: UsuarioId,
    pub funcionalidade: &'static str,
    pub prompt: &'a PromptLlm,
    pub mensagem: String,
}

struct Geracao<'a> {
    pedido: PedidoComTentativas<'a>,
    chave: ChaveParaUso,
    modelo: String,
    iniciada_em: OffsetDateTime,
}

/// Uma chamada ao provedor em curso; descartada antes do fim, vira um uso `cancelled` (CA-RF03.5).
struct ChamadaEmCurso<'a> {
    gerador: &'a GeradorComTentativas,
    geracao: &'a Geracao<'a>,
    inicio: OffsetDateTime,
    terminou: bool,
}

impl Drop for ChamadaEmCurso<'_> {
    fn drop(&mut self) {
        if self.terminou {
            return;
        }
        let uso = self
            .gerador
            .montar_uso(self.geracao, self.inicio, None, "cancelled");
        self.gerador.dependencias.usos.registrar_em_segundo_plano(uso);
    }
}

impl GeradorComTentativas {
    pub fn new(dependencias: DependenciasGerador) -> Self {
        Self { dependencias }
    }

    /// `montar` lê a resposta; o que ele recusa volta uma vez ao provedor para correção.
    pub async fn executar<T>(
        &self,
        pedido: PedidoComTentativas<'_>,
        montar: impl Fn(&str, OrigemGeracao) -> Result<T, ErroSaida>,
    ) -> Result<T, ErroAplicacao> {
        let geracao = self.preparar(pedido).await?;
        let mut correcao: Option<String> = None;
        let mut repeticoes = RepeticoesPorFalha::default();

        loop {
            let mensagem = montar_mensagem(&geracao.pedido.mensagem, correcao.as_deref());
            let inicio = self.dependencias.relogio.agora();

            match self.chamar_provedor(&geracao, &mensagem).await {
                Ok(resposta) => match montar(&resposta.texto, geracao.origem()) {
                    Ok(resultado) => {
                        self.registrar(&geracao, inicio, Some(&resposta), "ok").await;
                        return Ok(resultado);
                    }
                    Err(erro) => {
                        self.registrar(&geracao, inicio, Some(&resposta), erro.codigo())
                            .await;
                        if correcao.is_some()
                            || !cabe_outra_tentativa(self.decorrido(&geracao), Duration::ZERO)
                        {
                            return Err(ErroAplicacao::GeracaoFalhou);
                        }
                        correcao = Some(erro.to_string());
                    }
                },
                Err(falha) => {
                    self.registrar(&geracao, inicio, None, falha.erro.codigo()).await;
                    self.esperar_ou_desistir(&geracao, falha, &mut repeticoes).await?;
                }
            }
        }
    }

    async fn preparar<'a>(&self, pedido: PedidoComTentativas<'a>) -> Result<Geracao<'a>, ErroAplicacao> {
        let iniciada_em = self.dependencias.relogio.agora();
        let chave = self.dependencias.chaves.executar(pedido.usuario_id).await?;
        let modelo = chave
            .modelo
            .clone()
            .or_else(|| self.dependencias.gerador.modelo_padrao(chave.provedor));
        let Some(modelo) = modelo else {
            return Err(ErroAplicacao::ModeloNaoInformado);
        };
        Ok(Geracao {
            pedido,
            chave,
            modelo,
            iniciada_em,
        })
    }

    async fn chamar_provedor(
        &self,
        geracao: &Geracao<'_>,
        mensagem: &str,
    ) -> Result<RespostaLlm, FalhaGeracao> {
        let pedido = PedidoGeracao {
            provedor: geracao.chave.provedor,
            url_base: geracao.chave.url_base.as_ref(),
            chave: &geracao.chave.chave,
            modelo: &geracao.modelo,
            instrucoes: &geracao.pedido.prompt.instrucoes,
            mensagem,
            schema: &geracao.pedido.prompt.schema,
            maximo_tokens: MAXIMO_TOKENS,
        };
        let mut chamada = ChamadaEmCurso {
            gerador: self,
            geracao,
            inicio: self.dependencias.relogio.agora(),
            terminou: false,
        };
        let resultado = self.dependencias.gerador.gerar_estruturado(pedido).await;
        chamada.terminou = true;
        resultado
    }

    async fn esperar_ou_desistir(
        &self,
        geracao: &Geracao<'_>,
        falha: FalhaGeracao,
        repeticoes: &mut RepeticoesPorFalha,
    ) -> Result<(), ErroAplicacao> {
        if falha.erro == ErroLlm::ChaveInvalida {
            self.marcar_chave_invalida(geracao).await?;
        }
        let decorrido = self.decorrido(geracao);
        let Some(espera) = repeticoes.espera_para_repetir(falha.erro, falha.esperar, decorrido) else {
            return Err(ErroAplicacao::FalhaIa(falha.erro));
        };
        self.dependencias.pausa.esperar(espera).await;
        Ok(())
    }

    fn decorrido(&self, geracao: &Geracao<'_>) -> Duration {
        let decorrido = self.dependencias.relogio.agora() - geracao.iniciada_em;
        decorrido.try_into().unwrap_or_default()
    }

    /// Só marca se a chave guardada ainda for a usada: a pessoa pode tê-la trocado durante a geração.
    async fn marcar_chave_invalida(&self, geracao: &Geracao<'_>) -> Result<(), ErroAplicacao> {
        let atual = self
            .dependencias
            .chaves
            .executar(geracao.pedido.usuario_id)
            .await?;
        if atual.chave.expor() != geracao.chave.chave.expor() {
            return Ok(());
        }
        let configs = &self.dependencias.configs;
        if let Some((mut config, cifrada)) = configs.buscar_com_chave(geracao.pedido.usuario_id).await? {
            config.marcar_testada(StatusConfigLlm::Invalid, self.dependencias.relogio.agora());
            configs.salvar(&config, &cifrada).await?;
        }
        Ok(())
    }

    async fn registrar(
        &self,
        geracao: &Geracao<'_>,
        inicio: OffsetDateTime,
        resposta: Option<&RespostaLlm>,
        status: &'static str,
    ) {
        let uso = self.montar_uso(geracao, inicio, resposta, status);
        self.dependencias.usos.registrar(uso).await;
    }

    fn montar_uso(
        &self,
        geracao: &Geracao<'_>,
        inicio: OffsetDateTime,
        resposta: Option<&RespostaLlm>,
        status: &'static str,
    ) -> UsoLlm {
        let agora = self.dependencias.relogio.agora();
        UsoLlm {
            usuario_id: geracao.pedido.usuario_id,
            funcionalidade: geracao.pedido.funcionalidade,
            provedor: geracao.chave.provedor,
            modelo: geracao.modelo.clone(),
            versao_prompt: geracao.pedido.prompt.versao.clone(),
            tokens_entrada: resposta.and_then(|r| r.tokens_entrada),
            tokens_saida: resposta.and_then(|r| r.tokens_saida),
            latencia_ms: u32::try_from((agora - inicio).whole_milliseconds()).unwrap_or(u32::MAX),
            status,
            criado_em: agora,
        }
    }
}

impl Geracao<'_> {
    fn origem(&self) -> OrigemGeracao {
        OrigemGeracao {
            provedor: self.chave.provedor,
            modelo: self.modelo.clone(),
            versao_prompt: self.pedido.prompt.versao.clone(),
        }
    }
}

fn montar_mensagem(mensagem: &str, correcao: Option<&str>) -> String {
    match correcao {
        Some(erro) => format!(
            "{mensagem}\n\nA resposta anterior foi recusada: {erro}. Devolva o JSON completo corrigido."
        ),
        None => mensagem.to_string(),
    }
}
