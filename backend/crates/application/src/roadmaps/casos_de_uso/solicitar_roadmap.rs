use std::sync::Arc;

use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::roadmaps::RoadmapId;
use serde_json::Value;
use uuid::Uuid;

use super::{EntradaGerarRoadmap, GerarRoadmap};
use crate::compartilhado::{ErroAplicacao, Relogio, RepositorioIdempotencia, RequisicaoIdempotente, Reserva};
use crate::roadmaps::geracoes_em_andamento::GeracoesEmAndamento;

/// Gera uma vez só por chave de idempotência e uma de cada vez por pessoa.
pub struct SolicitarRoadmap {
    gerar: GerarRoadmap,
    idempotencia: Arc<dyn RepositorioIdempotencia>,
    relogio: Arc<dyn Relogio>,
    em_andamento: GeracoesEmAndamento,
}

impl SolicitarRoadmap {
    pub fn new(
        gerar: GerarRoadmap,
        idempotencia: Arc<dyn RepositorioIdempotencia>,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            gerar,
            idempotencia,
            relogio,
            em_andamento: GeracoesEmAndamento::default(),
        }
    }

    pub async fn executar(
        &self,
        requisicao: RequisicaoIdempotente,
        mut entrada: EntradaGerarRoadmap,
    ) -> Result<RoadmapId, ErroAplicacao> {
        let agora = self.relogio.agora();
        match self.idempotencia.reservar(&requisicao, agora).await? {
            Reserva::Nova => {}
            Reserva::EmAndamento => return Err(ErroAplicacao::RequisicaoEmAndamento),
            Reserva::RequisicaoDiferente => return Err(ErroAplicacao::ChaveIdempotenciaReutilizada),
            Reserva::Concluida { resposta } => return ler_id(&resposta),
        }

        let mut chave_reservada = ChaveReservada {
            idempotencia: self.idempotencia.as_ref(),
            usuario_id: requisicao.usuario_id,
            chave: requisicao.chave,
            terminou: false,
        };
        entrada.chave_idempotencia = Some(requisicao.chave);
        let resultado = self.gerar_se_livre(entrada).await;
        if resultado.is_err() {
            // Se nem isto funcionar, a chave vence sozinha: o erro que interessa é o da geração.
            let _ = self
                .idempotencia
                .liberar(requisicao.usuario_id, requisicao.chave)
                .await;
        }
        chave_reservada.terminou = true;
        resultado
    }

    async fn gerar_se_livre(&self, entrada: EntradaGerarRoadmap) -> Result<RoadmapId, ErroAplicacao> {
        let Some(_vaga) = self.em_andamento.ocupar(entrada.usuario_id) else {
            return Err(ErroAplicacao::GeracaoEmAndamento);
        };
        let roadmap = self.gerar.executar(entrada).await?;
        Ok(roadmap.id())
    }
}

/// Libera a chave quando a requisição é descartada antes de terminar.
struct ChaveReservada<'a> {
    idempotencia: &'a dyn RepositorioIdempotencia,
    usuario_id: UsuarioId,
    chave: ChaveIdempotencia,
    terminou: bool,
}

impl Drop for ChaveReservada<'_> {
    fn drop(&mut self) {
        if !self.terminou {
            self.idempotencia
                .liberar_em_segundo_plano(self.usuario_id, self.chave);
        }
    }
}

fn ler_id(resposta: &Value) -> Result<RoadmapId, ErroAplicacao> {
    let id = resposta["id"]
        .as_str()
        .and_then(|texto| Uuid::parse_str(texto).ok());
    match id {
        Some(id) => Ok(RoadmapId::from(id)),
        None => Err(ErroAplicacao::Inesperado(
            "resposta idempotente sem id".to_string(),
        )),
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
