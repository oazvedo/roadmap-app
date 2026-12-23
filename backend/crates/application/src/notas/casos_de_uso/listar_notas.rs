use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::{ErroTrilha, TarefaId};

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
        tarefa_id: Option<TarefaId>,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<DetalhesNota>, ErroAplicacao> {
        if let Some(tarefa_id) = tarefa_id
            && !self.notas.tarefa_e_do_usuario(usuario_id, tarefa_id).await?
        {
            return Err(ErroTrilha::TarefaNaoEncontrada.into());
        }
        Ok(self.notas.listar(usuario_id, tarefa_id, pagina).await?)
    }
}
