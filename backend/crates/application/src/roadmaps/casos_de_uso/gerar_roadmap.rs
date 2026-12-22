use std::sync::Arc;
use std::time::Duration;

use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::ia::StatusConfigLlm;
use domain::roadmaps::{EntradaPedidoRoadmap, OrigemGeracao, PedidoRoadmap, Roadmap};
use serde_json::json;
use time::{Date, OffsetDateTime};

use crate::compartilhado::{ErroAplicacao, Relogio};
use crate::ia::ErroLlm;
use crate::ia::casos_de_uso::{ChaveParaUso, ObterChaveParaUso};
use crate::ia::portas::RepositorioConfigsLlm;
use crate::roadmaps::politica_tentativas::{RepeticoesPorFalha, cabe_outra_tentativa};
use crate::roadmaps::portas::*;
use crate::roadmaps::{ErroSaida, interpretar};

const FUNCIONALIDADE: &str = "roadmap_generation";
const MAXIMO_TOKENS: u32 = 16_000;

pub struct EntradaGerarRoadmap {
    pub usuario_id: UsuarioId,
    pub chave_idempotencia: Option<ChaveIdempotencia>,
    pub cargo_atual: String,
    pub cargo_alvo: String,
    pub anos_experiencia: Option<u8>,
    pub stack: Vec<String>,
    pub horas_por_semana: Option<u8>,
    pub prazo: Option<Date>,
    pub objetivos: Option<String>,
}

pub struct PromptRoadmap {
    pub versao: String,
    pub instrucoes: String,
    pub schema: String,
}

pub struct DependenciasGerarRoadmap {
    pub chaves: Arc<ObterChaveParaUso>,
    pub configs: Arc<dyn RepositorioConfigsLlm>,
    pub gerador: Arc<dyn GeradorLlm>,
    pub roadmaps: Arc<dyn RepositorioRoadmaps>,
    pub usos: Arc<dyn RegistroUsoLlm>,
    pub relogio: Arc<dyn Relogio>,
    pub pausa: Arc<dyn Pausa>,
    pub prompt: PromptRoadmap,
}

pub struct GerarRoadmap {
    dependencias: DependenciasGerarRoadmap,
}

struct Geracao {
    usuario_id: UsuarioId,
    pedido: PedidoRoadmap,
    chave: ChaveParaUso,
    modelo: String,
    iniciada_em: OffsetDateTime,
}

/// Uma chamada ao provedor em curso; descartada antes do fim, vira um uso `cancelled` (CA-RF03.5).
struct ChamadaEmCurso<'a> {
    caso_de_uso: &'a GerarRoadmap,
    geracao: &'a Geracao,
    inicio: OffsetDateTime,
    terminou: bool,
}

impl Drop for ChamadaEmCurso<'_> {
    fn drop(&mut self) {
        if self.terminou {
            return;
        }
        let uso = self
            .caso_de_uso
            .montar_uso(self.geracao, self.inicio, None, "cancelled");
        self.caso_de_uso.dependencias.usos.registrar_em_segundo_plano(uso);
    }
}

impl GerarRoadmap {
    pub fn new(dependencias: DependenciasGerarRoadmap) -> Self {
        Self { dependencias }
    }

    pub async fn executar(&self, entrada: EntradaGerarRoadmap) -> Result<Roadmap, ErroAplicacao> {
        let chave_idempotencia = entrada.chave_idempotencia;
        let geracao = self.preparar(entrada).await?;
        let mensagem = descrever_pedido(&geracao.pedido, geracao.iniciada_em.date());
        let mut correcao: Option<String> = None;
        let mut repeticoes = RepeticoesPorFalha::default();

        loop {
            let mensagem_da_tentativa = match &correcao {
                Some(erro) => format!(
                    "{mensagem}\n\nA resposta anterior foi recusada: {erro}. Devolva o JSON completo corrigido."
                ),
                None => mensagem.clone(),
            };
            let inicio = self.dependencias.relogio.agora();
            let resultado = self.chamar_provedor(&geracao, &mensagem_da_tentativa).await;

            match resultado {
                Ok(resposta) => match self.montar_roadmap(&geracao, &resposta.texto) {
                    Ok(roadmap) => {
                        self.registrar(&geracao, inicio, Some(&resposta), "ok").await;
                        let roadmaps = &self.dependencias.roadmaps;
                        roadmaps.salvar(&roadmap, chave_idempotencia).await?;
                        return Ok(roadmap);
                    }
                    Err((codigo, erro)) => {
                        self.registrar(&geracao, inicio, Some(&resposta), codigo).await;
                        if correcao.is_some()
                            || !cabe_outra_tentativa(self.decorrido(&geracao), Duration::ZERO)
                        {
                            return Err(ErroAplicacao::GeracaoFalhou);
                        }
                        correcao = Some(erro);
                    }
                },
                Err(falha) => {
                    self.registrar(&geracao, inicio, None, falha.erro.codigo()).await;
                    self.esperar_ou_desistir(&geracao, falha, &mut repeticoes).await?;
                }
            }
        }
    }

    async fn preparar(&self, entrada: EntradaGerarRoadmap) -> Result<Geracao, ErroAplicacao> {
        let agora = self.dependencias.relogio.agora();
        let dados = EntradaPedidoRoadmap {
            cargo_atual: &entrada.cargo_atual,
            cargo_alvo: &entrada.cargo_alvo,
            anos_experiencia: entrada.anos_experiencia,
            stack: &entrada.stack,
            horas_por_semana: entrada.horas_por_semana,
            prazo: entrada.prazo,
            objetivos: entrada.objetivos.as_deref(),
        };
        let pedido = PedidoRoadmap::new(dados, agora.date())?;
        let chave = self.dependencias.chaves.executar(entrada.usuario_id).await?;
        let modelo = chave
            .modelo
            .clone()
            .or_else(|| self.dependencias.gerador.modelo_padrao(chave.provedor));
        let Some(modelo) = modelo else {
            return Err(ErroAplicacao::ModeloNaoInformado);
        };

        Ok(Geracao {
            usuario_id: entrada.usuario_id,
            pedido,
            chave,
            modelo,
            iniciada_em: agora,
        })
    }

    async fn chamar_provedor(&self, geracao: &Geracao, mensagem: &str) -> Result<RespostaLlm, FalhaGeracao> {
        let pedido = PedidoGeracao {
            provedor: geracao.chave.provedor,
            url_base: geracao.chave.url_base.as_ref(),
            chave: &geracao.chave.chave,
            modelo: &geracao.modelo,
            instrucoes: &self.dependencias.prompt.instrucoes,
            mensagem,
            schema: &self.dependencias.prompt.schema,
            maximo_tokens: MAXIMO_TOKENS,
        };
        let mut chamada = ChamadaEmCurso {
            caso_de_uso: self,
            geracao,
            inicio: self.dependencias.relogio.agora(),
            terminou: false,
        };
        let resultado = self.dependencias.gerador.gerar_estruturado(pedido).await;
        chamada.terminou = true;
        resultado
    }

    /// Em caso de recusa, devolve o código para o registro de uso e o texto para a correção.
    fn montar_roadmap(&self, geracao: &Geracao, texto: &str) -> Result<Roadmap, (&'static str, String)> {
        let fases = match interpretar(texto) {
            Ok(fases) => fases,
            Err(erro @ ErroSaida::JsonInvalido) => return Err(("invalid_output", erro.to_string())),
            Err(erro) => return Err(("schema_violation", erro.to_string())),
        };
        let origem = OrigemGeracao {
            provedor: geracao.chave.provedor,
            modelo: geracao.modelo.clone(),
            versao_prompt: self.dependencias.prompt.versao.clone(),
        };
        Roadmap::novo(
            geracao.usuario_id,
            geracao.pedido.clone(),
            origem,
            fases,
            self.dependencias.relogio.agora(),
        )
        .map_err(|erro| ("schema_violation", erro.to_string()))
    }

    async fn esperar_ou_desistir(
        &self,
        geracao: &Geracao,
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

    fn decorrido(&self, geracao: &Geracao) -> Duration {
        let decorrido = self.dependencias.relogio.agora() - geracao.iniciada_em;
        decorrido.try_into().unwrap_or_default()
    }

    /// Só marca se a chave guardada ainda for a usada: a pessoa pode tê-la trocado durante a geração.
    async fn marcar_chave_invalida(&self, geracao: &Geracao) -> Result<(), ErroAplicacao> {
        let atual = self.dependencias.chaves.executar(geracao.usuario_id).await?;
        if atual.chave.expor() != geracao.chave.chave.expor() {
            return Ok(());
        }
        let configs = &self.dependencias.configs;
        if let Some((mut config, cifrada)) = configs.buscar_com_chave(geracao.usuario_id).await? {
            config.marcar_testada(StatusConfigLlm::Invalid, self.dependencias.relogio.agora());
            configs.salvar(&config, &cifrada).await?;
        }
        Ok(())
    }

    async fn registrar(
        &self,
        geracao: &Geracao,
        inicio: OffsetDateTime,
        resposta: Option<&RespostaLlm>,
        status: &'static str,
    ) {
        let uso = self.montar_uso(geracao, inicio, resposta, status);
        self.dependencias.usos.registrar(uso).await;
    }

    fn montar_uso(
        &self,
        geracao: &Geracao,
        inicio: OffsetDateTime,
        resposta: Option<&RespostaLlm>,
        status: &'static str,
    ) -> UsoLlm {
        let agora = self.dependencias.relogio.agora();
        UsoLlm {
            usuario_id: geracao.usuario_id,
            funcionalidade: FUNCIONALIDADE,
            provedor: geracao.chave.provedor,
            modelo: geracao.modelo.clone(),
            versao_prompt: self.dependencias.prompt.versao.clone(),
            tokens_entrada: resposta.and_then(|r| r.tokens_entrada),
            tokens_saida: resposta.and_then(|r| r.tokens_saida),
            latencia_ms: u32::try_from((agora - inicio).whole_milliseconds()).unwrap_or(u32::MAX),
            status,
            criado_em: agora,
        }
    }
}

/// O que a pessoa digitou vai como JSON na mensagem, nunca misturado às instruções (CA-RF03.6).
fn descrever_pedido(pedido: &PedidoRoadmap, hoje: Date) -> String {
    let semanas_ate_o_prazo = pedido.prazo().map(|prazo| (prazo - hoje).whole_weeks());
    json!({
        "currentRole": pedido.cargo_atual(),
        "targetRole": pedido.cargo_alvo(),
        "experienceYears": pedido.anos_experiencia(),
        "currentStack": pedido.stack(),
        "weeklyHours": pedido.horas_por_semana(),
        "weeksUntilTarget": semanas_ate_o_prazo,
        "goals": pedido.objetivos(),
    })
    .to_string()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::roadmaps::fakes::{Cenario, resposta_valida};

    #[tokio::test]
    async fn ca_03_1_gera_salva_e_registra_o_uso() {
        let cenario = Cenario::com_chave("anthropic", None).await;
        cenario.responder(Ok(resposta_valida()));

        let roadmap = cenario.gerar("Tech Lead").await.unwrap();

        assert_eq!(roadmap.fases().len(), 3);
        assert_eq!(roadmap.origem().modelo, "modelo-padrao");
        assert_eq!(cenario.salvos(), 1);
        assert_eq!(cenario.status_dos_usos(), ["ok"]);
        assert!(cenario.mensagens()[0].contains("\"targetRole\":\"Tech Lead\""));
    }

    #[tokio::test]
    async fn ca_03_2_pedido_invalido_ou_sem_modelo_nao_chama_o_provedor() {
        let cenario = Cenario::com_chave("openai_compatible", None).await;

        let sem_cargo = cenario.gerar("").await.unwrap_err();
        let sem_modelo = cenario.gerar("Tech Lead").await.unwrap_err();

        assert!(matches!(sem_cargo, ErroAplicacao::PedidoRoadmap(_)));
        assert_eq!(sem_modelo, ErroAplicacao::ModeloNaoInformado);
        assert!(cenario.mensagens().is_empty());
    }

    #[tokio::test]
    async fn saida_invalida_ganha_uma_correcao() {
        let cenario = Cenario::com_chave("anthropic", Some("meu-modelo")).await;
        cenario.responder(Ok("não sei"));
        cenario.responder(Ok(resposta_valida()));

        cenario.gerar("Tech Lead").await.unwrap();

        assert_eq!(cenario.status_dos_usos(), ["invalid_output", "ok"]);
        assert!(cenario.mensagens()[1].contains("A resposta anterior foi recusada"));
    }

    #[tokio::test]
    async fn ca_03_4_duas_saidas_invalidas_nao_salvam_nada() {
        let cenario = Cenario::com_chave("anthropic", None).await;
        cenario.responder(Ok(r#"{"phases":[]}"#));
        cenario.responder(Ok(r#"{"outro":1}"#));

        let erro = cenario.gerar("Tech Lead").await.unwrap_err();

        assert_eq!(erro, ErroAplicacao::GeracaoFalhou);
        assert_eq!(cenario.salvos(), 0);
        assert_eq!(
            cenario.status_dos_usos(),
            ["schema_violation", "schema_violation"]
        );
    }

    #[test]
    fn o_pedido_diz_quantas_semanas_faltam_ate_o_prazo() {
        let hoje = OffsetDateTime::UNIX_EPOCH.date();
        let dados = EntradaPedidoRoadmap {
            cargo_atual: "Dev",
            cargo_alvo: "Tech Lead",
            anos_experiencia: None,
            stack: &[],
            horas_por_semana: None,
            prazo: Some(hoje + time::Duration::weeks(10)),
            objetivos: None,
        };
        let pedido = PedidoRoadmap::new(dados, hoje).unwrap();

        assert!(descrever_pedido(&pedido, hoje).contains("\"weeksUntilTarget\":10"));
    }

    #[tokio::test]
    async fn repete_conforme_o_erro_do_provedor() {
        for (erro, chamadas) in [
            (ErroLlm::LimiteRequisicoes, 3),
            (ErroLlm::ProvedorIndisponivel, 3),
            (ErroLlm::Timeout, 1),
            (ErroLlm::CotaEsgotada, 1),
        ] {
            let cenario = Cenario::com_chave("anthropic", None).await;
            for _ in 0..chamadas {
                cenario.responder(Err(erro));
            }

            let resultado = cenario.gerar("Tech Lead").await;

            assert_eq!(resultado.unwrap_err(), ErroAplicacao::FalhaIa(erro));
            assert_eq!(cenario.mensagens().len(), chamadas, "{erro}");
        }
    }

    #[tokio::test]
    async fn ca_rf03_5_descartar_durante_a_chamada_registra_o_cancelamento() {
        let cenario = Cenario::com_chave("anthropic", None).await;
        cenario.nao_responder();

        tokio::select! {
            biased;
            _ = cenario.gerar("Tech Lead") => panic!("a geração não deveria terminar"),
            () = std::future::ready(()) => {}
        }

        assert_eq!(cenario.status_dos_usos(), ["cancelled"]);
        assert_eq!(cenario.salvos(), 0);
    }

    #[tokio::test]
    async fn ca_rf03_4_chave_recusada_marca_a_configuracao() {
        let cenario = Cenario::com_chave("anthropic", None).await;
        cenario.responder(Err(ErroLlm::ChaveInvalida));

        cenario.gerar("Tech Lead").await.unwrap_err();

        assert_eq!(cenario.status_da_chave(), StatusConfigLlm::Invalid);
    }
}
