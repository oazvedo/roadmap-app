use std::sync::Arc;

use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::roadmaps::{EntradaPedidoRoadmap, PedidoRoadmap, Roadmap};
use serde_json::json;
use time::Date;

use crate::compartilhado::{ErroAplicacao, Relogio};
use crate::roadmaps::gerador_com_tentativas::{GeradorComTentativas, PedidoComTentativas, PromptLlm};
use crate::roadmaps::interpretar;
use crate::roadmaps::portas::RepositorioRoadmaps;

const FUNCIONALIDADE: &str = "roadmap_generation";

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

pub struct GerarRoadmap {
    gerador: Arc<GeradorComTentativas>,
    roadmaps: Arc<dyn RepositorioRoadmaps>,
    relogio: Arc<dyn Relogio>,
    prompt: PromptLlm,
}

impl GerarRoadmap {
    pub fn new(
        gerador: Arc<GeradorComTentativas>,
        roadmaps: Arc<dyn RepositorioRoadmaps>,
        relogio: Arc<dyn Relogio>,
        prompt: PromptLlm,
    ) -> Self {
        Self {
            gerador,
            roadmaps,
            relogio,
            prompt,
        }
    }

    pub async fn executar(&self, entrada: EntradaGerarRoadmap) -> Result<Roadmap, ErroAplicacao> {
        let usuario_id = entrada.usuario_id;
        let hoje = self.relogio.agora().date();
        let pedido = montar_pedido(&entrada, hoje)?;
        let chamada = PedidoComTentativas {
            usuario_id,
            funcionalidade: FUNCIONALIDADE,
            prompt: &self.prompt,
            mensagem: descrever_pedido(&pedido, hoje),
        };

        let roadmap = self
            .gerador
            .executar(chamada, |texto, origem| {
                let fases = interpretar(texto)?;
                let agora = self.relogio.agora();
                Ok(Roadmap::novo(usuario_id, pedido.clone(), origem, fases, agora)?)
            })
            .await?;
        self.roadmaps.salvar(&roadmap, entrada.chave_idempotencia).await?;
        Ok(roadmap)
    }
}

fn montar_pedido(entrada: &EntradaGerarRoadmap, hoje: Date) -> Result<PedidoRoadmap, ErroAplicacao> {
    let dados = EntradaPedidoRoadmap {
        cargo_atual: &entrada.cargo_atual,
        cargo_alvo: &entrada.cargo_alvo,
        anos_experiencia: entrada.anos_experiencia,
        stack: &entrada.stack,
        horas_por_semana: entrada.horas_por_semana,
        prazo: entrada.prazo,
        objetivos: entrada.objetivos.as_deref(),
    };
    Ok(PedidoRoadmap::new(dados, hoje)?)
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
    use crate::ia::ErroLlm;
    use crate::roadmaps::fakes::{Cenario, resposta_valida};
    use domain::ia::StatusConfigLlm;
    use time::OffsetDateTime;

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
            (ErroLlm::PedidoRecusado, 1),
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

    #[tokio::test]
    async fn rnf_14_pedido_recusado_nao_mexe_na_chave() {
        let cenario = Cenario::com_chave("anthropic", None).await;
        let antes = cenario.status_da_chave();
        cenario.responder(Err(ErroLlm::PedidoRecusado));

        cenario.gerar("Tech Lead").await.unwrap_err();

        assert_eq!(cenario.status_da_chave(), antes);
    }
}
