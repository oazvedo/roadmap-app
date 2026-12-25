use std::sync::Arc;

use domain::bloqueios::BloqueioId;
use domain::compartilhado::UsuarioId;
use domain::roadmaps::TarefaId;

use crate::bloqueios::portas::{RemocaoDeTarefa, RepositorioBloqueios, RepositorioTarefasDeConselho};
use crate::compartilhado::{ErroAplicacao, Relogio};

pub struct DesfazerSugestao {
    bloqueios: Arc<dyn RepositorioBloqueios>,
    tarefas: Arc<dyn RepositorioTarefasDeConselho>,
    relogio: Arc<dyn Relogio>,
}

impl DesfazerSugestao {
    pub fn new(
        bloqueios: Arc<dyn RepositorioBloqueios>,
        tarefas: Arc<dyn RepositorioTarefasDeConselho>,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            bloqueios,
            tarefas,
            relogio,
        }
    }

    /// Repetir dá certo: a tarefa que já saiu não é erro.
    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        bloqueio_id: BloqueioId,
        tarefa_id: TarefaId,
    ) -> Result<(), ErroAplicacao> {
        if self.bloqueios.buscar(usuario_id, bloqueio_id).await?.is_none() {
            return Err(ErroAplicacao::BloqueioNaoEncontrado);
        }
        let agora = self.relogio.agora();
        let remocao = self
            .tarefas
            .remover((usuario_id, bloqueio_id), tarefa_id, agora)
            .await?;
        match remocao {
            RemocaoDeTarefa::Removida | RemocaoDeTarefa::Inexistente => Ok(()),
            RemocaoDeTarefa::EmUso => Err(ErroAplicacao::TarefaEmUso),
        }
    }
}
