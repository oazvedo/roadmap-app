use std::sync::Arc;

use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{ErroAplicacao, Relogio, RepositorioIdempotencia, RequisicaoIdempotente, Reserva};

/// Executa uma vez só por chave de idempotência.
#[derive(Clone)]
pub struct OperacaoUnica {
    idempotencia: Arc<dyn RepositorioIdempotencia>,
    relogio: Arc<dyn Relogio>,
}

impl OperacaoUnica {
    pub fn new(idempotencia: Arc<dyn RepositorioIdempotencia>, relogio: Arc<dyn Relogio>) -> Self {
        Self {
            idempotencia,
            relogio,
        }
    }

    /// `operacao` só começa se a chave for nova, e precisa concluí-la junto com o que salvar.
    pub async fn executar(
        &self,
        requisicao: RequisicaoIdempotente,
        operacao: impl Future<Output = Result<Uuid, ErroAplicacao>>,
    ) -> Result<Uuid, ErroAplicacao> {
        let operacao = async { Ok(json!({ "id": operacao.await? })) };
        ler_id(&self.executar_com_resposta(requisicao, operacao).await?)
    }

    /// Para o que não cria um só registro: a resposta inteira é guardada e devolvida na repetição.
    pub async fn executar_com_resposta(
        &self,
        requisicao: RequisicaoIdempotente,
        operacao: impl Future<Output = Result<Value, ErroAplicacao>>,
    ) -> Result<Value, ErroAplicacao> {
        let agora = self.relogio.agora();
        match self.idempotencia.reservar(&requisicao, agora).await? {
            Reserva::Nova => {}
            Reserva::EmAndamento => return Err(ErroAplicacao::RequisicaoEmAndamento),
            Reserva::RequisicaoDiferente => return Err(ErroAplicacao::ChaveIdempotenciaReutilizada),
            Reserva::Concluida { resposta } => return Ok(resposta),
        }

        let mut chave_reservada = ChaveReservada {
            idempotencia: self.idempotencia.as_ref(),
            usuario_id: requisicao.usuario_id,
            chave: requisicao.chave,
            terminou: false,
        };
        let resultado = operacao.await;
        if resultado.is_err() {
            // Se nem isto funcionar, a chave vence sozinha: o erro que interessa é o da operação.
            let _ = self
                .idempotencia
                .liberar(requisicao.usuario_id, requisicao.chave)
                .await;
        }
        chave_reservada.terminou = true;
        resultado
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

fn ler_id(resposta: &Value) -> Result<Uuid, ErroAplicacao> {
    let id = resposta["id"]
        .as_str()
        .and_then(|texto| Uuid::parse_str(texto).ok());
    match id {
        Some(id) => Ok(id),
        None => Err(ErroAplicacao::Inesperado(
            "resposta idempotente sem id".to_string(),
        )),
    }
}
