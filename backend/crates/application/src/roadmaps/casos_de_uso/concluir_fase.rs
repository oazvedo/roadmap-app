use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::{FaseId, RoadmapId};

use crate::compartilhado::{ErroAplicacao, Relogio};
use crate::roadmaps::portas::RepositorioTrilha;

pub struct ConcluirFase {
    trilhas: Arc<dyn RepositorioTrilha>,
    relogio: Arc<dyn Relogio>,
}

impl ConcluirFase {
    pub fn new(trilhas: Arc<dyn RepositorioTrilha>, relogio: Arc<dyn Relogio>) -> Self {
        Self { trilhas, relogio }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        roadmap_id: RoadmapId,
        fase_id: FaseId,
    ) -> Result<(), ErroAplicacao> {
        let Some(aberta) = self.trilhas.abrir(usuario_id, roadmap_id).await? else {
            return Err(ErroAplicacao::RoadmapNaoEncontrado);
        };
        let mut trilha = aberta.trilha();
        trilha.concluir(fase_id)?;
        aberta.salvar(&trilha, self.relogio.agora()).await?;
        Ok(())
    }
}
