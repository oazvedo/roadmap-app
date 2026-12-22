use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::{FaseId, RoadmapId};

use crate::compartilhado::{ErroAplicacao, Relogio};
use crate::roadmaps::portas::RepositorioTrilha;

pub struct ReordenarFases {
    trilhas: Arc<dyn RepositorioTrilha>,
    relogio: Arc<dyn Relogio>,
}

impl ReordenarFases {
    pub fn new(trilhas: Arc<dyn RepositorioTrilha>, relogio: Arc<dyn Relogio>) -> Self {
        Self { trilhas, relogio }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        roadmap_id: RoadmapId,
        ids: &[FaseId],
    ) -> Result<(), ErroAplicacao> {
        let Some(aberta) = self.trilhas.abrir(usuario_id, roadmap_id).await? else {
            return Err(ErroAplicacao::RoadmapNaoEncontrado);
        };
        let mut trilha = aberta.trilha();
        trilha.reordenar(ids)?;
        aberta.salvar(&trilha, self.relogio.agora()).await?;
        Ok(())
    }
}
