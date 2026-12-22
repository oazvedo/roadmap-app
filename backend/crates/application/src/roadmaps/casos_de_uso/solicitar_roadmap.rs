use std::sync::Arc;

use domain::roadmaps::RoadmapId;

use super::{EntradaGerarRoadmap, GerarRoadmap};
use crate::compartilhado::{ErroAplicacao, RequisicaoIdempotente};
use crate::roadmaps::geracao_unica::GeracaoUnica;

pub struct SolicitarRoadmap {
    gerar: GerarRoadmap,
    geracao_unica: Arc<GeracaoUnica>,
}

impl SolicitarRoadmap {
    pub fn new(gerar: GerarRoadmap, geracao_unica: Arc<GeracaoUnica>) -> Self {
        Self { gerar, geracao_unica }
    }

    pub async fn executar(
        &self,
        requisicao: RequisicaoIdempotente,
        mut entrada: EntradaGerarRoadmap,
    ) -> Result<RoadmapId, ErroAplicacao> {
        entrada.chave_idempotencia = Some(requisicao.chave);
        let gerar = async { Ok(self.gerar.executar(entrada).await?.id()) };
        self.geracao_unica.executar(requisicao, gerar).await
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::roadmaps::fakes::{Cenario, resposta_valida};

    #[tokio::test]
    async fn ca_rf03_1_a_repeticao_devolve_o_mesmo_id_sem_gerar() {
        let cenario = Cenario::com_chave("anthropic", None).await;
        cenario.responder(Ok(resposta_valida()));
        let caso = cenario.solicitar_roadmap();
        let requisicao = cenario.requisicao();

        let primeira = caso
            .executar(requisicao.clone(), cenario.entrada("Tech Lead"))
            .await;
        let segunda = caso.executar(requisicao, cenario.entrada("Tech Lead")).await;

        assert_eq!(primeira.unwrap(), segunda.unwrap());
        assert_eq!(cenario.mensagens().len(), 1);
    }

    #[tokio::test]
    async fn ca_rf03_7_depois_de_uma_falha_a_mesma_chave_gera_de_novo() {
        let cenario = Cenario::com_chave("anthropic", None).await;
        cenario.responder(Ok(resposta_valida()));
        let caso = cenario.solicitar_roadmap();
        let requisicao = cenario.requisicao();

        let falha = caso.executar(requisicao.clone(), cenario.entrada("")).await;
        let sucesso = caso.executar(requisicao, cenario.entrada("Tech Lead")).await;

        assert!(matches!(falha, Err(ErroAplicacao::PedidoRoadmap(_))));
        assert!(sucesso.is_ok());
    }

    #[tokio::test]
    async fn ca_rf03_7_depois_de_descartada_a_mesma_chave_gera_de_novo() {
        let cenario = Cenario::com_chave("anthropic", None).await;
        cenario.nao_responder();
        let caso = cenario.solicitar_roadmap();
        let requisicao = cenario.requisicao();

        tokio::select! {
            biased;
            _ = caso.executar(requisicao.clone(), cenario.entrada("Tech Lead")) => {}
            _ = std::future::ready(()) => {}
        }
        cenario.voltar_a_responder(resposta_valida());
        let repetida = caso.executar(requisicao, cenario.entrada("Tech Lead")).await;

        assert!(repetida.is_ok());
    }

    #[tokio::test]
    async fn ca_rf03_8_recusa_a_segunda_geracao_e_libera_depois_do_cancelamento() {
        let cenario = Cenario::com_chave("anthropic", None).await;
        cenario.nao_responder();
        let caso = cenario.solicitar_roadmap();

        let segunda = tokio::select! {
            biased;
            _ = caso.executar(cenario.requisicao(), cenario.entrada("Tech Lead")) => None,
            segunda = caso.executar(cenario.requisicao(), cenario.entrada("Tech Lead")) => Some(segunda),
        };
        assert_eq!(segunda.unwrap().unwrap_err(), ErroAplicacao::GeracaoEmAndamento);

        cenario.voltar_a_responder(resposta_valida());
        let terceira = caso
            .executar(cenario.requisicao(), cenario.entrada("Tech Lead"))
            .await;
        assert!(terceira.is_ok());
    }
}
