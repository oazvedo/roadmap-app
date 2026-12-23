use async_trait::async_trait;
use domain::bloqueios::{BloqueioId, StatusBloqueio};
use domain::compartilhado::UsuarioId;
use time::{Date, OffsetDateTime};

use crate::bloqueios::leitura::{ContagensDoResumo, DetalhesBloqueio};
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
    async fn buscar(
        &self,
        usuario_id: UsuarioId,
        bloqueio_id: BloqueioId,
    ) -> Result<Option<DetalhesBloqueio>, ErroRepositorio>;
    /// Só muda o bloqueio aberto desta pessoa; repetir não muda a data.
    async fn resolver(
        &self,
        usuario_id: UsuarioId,
        bloqueio_id: BloqueioId,
        agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio>;
    async fn contar(
        &self,
        usuario_id: UsuarioId,
        notas_desde: Date,
    ) -> Result<ContagensDoResumo, ErroRepositorio>;
}
