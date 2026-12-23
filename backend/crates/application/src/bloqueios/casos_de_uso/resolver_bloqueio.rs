use std::sync::Arc;

use domain::bloqueios::BloqueioId;
use domain::compartilhado::UsuarioId;

use crate::bloqueios::leitura::DetalhesBloqueio;
use crate::bloqueios::portas::RepositorioBloqueios;
use crate::compartilhado::{ErroAplicacao, Relogio};

pub struct ResolverBloqueio {
    bloqueios: Arc<dyn RepositorioBloqueios>,
    relogio: Arc<dyn Relogio>,
}

impl ResolverBloqueio {
    pub fn new(bloqueios: Arc<dyn RepositorioBloqueios>, relogio: Arc<dyn Relogio>) -> Self {
        Self { bloqueios, relogio }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        bloqueio_id: BloqueioId,
    ) -> Result<DetalhesBloqueio, ErroAplicacao> {
        let agora = self.relogio.agora();
        self.bloqueios.resolver(usuario_id, bloqueio_id, agora).await?;
        match self.bloqueios.buscar(usuario_id, bloqueio_id).await? {
            Some(bloqueio) => Ok(bloqueio),
            None => Err(ErroAplicacao::BloqueioNaoEncontrado),
        }
    }
}
