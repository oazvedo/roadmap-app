use async_trait::async_trait;
use domain::bloqueios::StatusBloqueio;
use domain::compartilhado::UsuarioId;

use crate::bloqueios::leitura::DetalhesBloqueio;
use crate::compartilhado::{ErroRepositorio, RequisicaoPagina, ResultadoPaginado};

#[async_trait]
pub trait RepositorioBloqueios: Send + Sync {
    /// Abertos: da maior para a menor severidade, depois do mais novo. Resolvidos: do mais novo.
    async fn listar(
        &self,
        usuario_id: UsuarioId,
        status: StatusBloqueio,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<DetalhesBloqueio>, ErroRepositorio>;
}
