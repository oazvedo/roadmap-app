use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use serde_json::Value;
use time::{Duration, OffsetDateTime};

use super::ErroRepositorio;

pub const VALIDADE_DA_CHAVE: Duration = Duration::hours(24);
/// Acima do limite de 2 minutos da geração (ADR-0011): depois disso, quem processava não existe mais.
pub const LIMITE_DO_PROCESSAMENTO: Duration = Duration::minutes(3);

#[derive(Debug, Clone)]
pub struct RequisicaoIdempotente {
    pub usuario_id: UsuarioId,
    pub chave: ChaveIdempotencia,
    pub metodo: String,
    pub caminho: String,
    pub hash_do_corpo: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reserva {
    /// A requisição pode executar; a chave fica em processamento.
    Nova,
    EmAndamento,
    /// A chave já foi usada em outra requisição.
    RequisicaoDiferente,
    Concluida {
        resposta: Value,
    },
}

#[async_trait]
pub trait RepositorioIdempotencia: Send + Sync {
    async fn reservar(
        &self,
        requisicao: &RequisicaoIdempotente,
        agora: OffsetDateTime,
    ) -> Result<Reserva, ErroRepositorio>;
    /// Para quando a operação falha: repetir com a mesma chave executa de novo.
    async fn liberar(&self, usuario_id: UsuarioId, chave: ChaveIdempotencia) -> Result<(), ErroRepositorio>;
}
