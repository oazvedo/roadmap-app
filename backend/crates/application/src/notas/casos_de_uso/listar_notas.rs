use std::sync::Arc;

use domain::compartilhado::UsuarioId;

use crate::compartilhado::{ErroAplicacao, RequisicaoPagina, ResultadoPaginado};
use crate::notas::leitura::DetalhesNota;
use crate::notas::portas::RepositorioNotas;

pub struct ListarNotas {
    notas: Arc<dyn RepositorioNotas>,
}

impl ListarNotas {
    pub fn new(notas: Arc<dyn RepositorioNotas>) -> Self {
        Self { notas }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<DetalhesNota>, ErroAplicacao> {
        Ok(self.notas.listar(usuario_id, pagina).await?)
    }
}
