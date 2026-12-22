use std::sync::Arc;

use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::roadmaps::RoadmapId;
use serde_json::Value;
use uuid::Uuid;

use super::geracoes_em_andamento::GeracoesEmAndamento;
use crate::compartilhado::{ErroAplicacao, Relogio, RepositorioIdempotencia, RequisicaoIdempotente, Reserva};

/// Gera uma vez só por chave de idempotência e uma de cada vez por pessoa, seja o que for gerado.
pub struct GeracaoUnica {
    idempotencia: Arc<dyn RepositorioIdempotencia>,
    relogio: Arc<dyn Relogio>,
    em_andamento: GeracoesEmAndamento,
}

impl GeracaoUnica {
    pub fn new(idempotencia: Arc<dyn RepositorioIdempotencia>, relogio: Arc<dyn Relogio>) -> Self {
        Self {
            idempotencia,
            relogio,
            em_andamento: GeracoesEmAndamento::default(),
        }
    }

    /// `gerar` só começa se a chave for nova, e precisa concluí-la junto com o que salvar.
    pub async fn executar(
        &self,
        requisicao: RequisicaoIdempotente,
        gerar: impl Future<Output = Result<RoadmapId, ErroAplicacao>>,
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
        let resultado = self.gerar_se_livre(requisicao.usuario_id, gerar).await;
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

    async fn gerar_se_livre(
        &self,
        usuario_id: UsuarioId,
        gerar: impl Future<Output = Result<RoadmapId, ErroAplicacao>>,
    ) -> Result<RoadmapId, ErroAplicacao> {
        let Some(_vaga) = self.em_andamento.ocupar(usuario_id) else {
            return Err(ErroAplicacao::GeracaoEmAndamento);
        };
        gerar.await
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
