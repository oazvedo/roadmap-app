use std::sync::Arc;

use domain::bloqueios::StatusBloqueio;
use domain::compartilhado::UsuarioId;

use crate::bloqueios::leitura::DetalhesBloqueio;
use crate::bloqueios::portas::RepositorioBloqueios;
use crate::compartilhado::{ErroAplicacao, RequisicaoPagina, ResultadoPaginado};

pub struct ListarBloqueios {
    bloqueios: Arc<dyn RepositorioBloqueios>,
}

impl ListarBloqueios {
    pub fn new(bloqueios: Arc<dyn RepositorioBloqueios>) -> Self {
        Self { bloqueios }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        status: StatusBloqueio,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<DetalhesBloqueio>, ErroAplicacao> {
        Ok(self.bloqueios.listar(usuario_id, status, pagina).await?)
    }
}
