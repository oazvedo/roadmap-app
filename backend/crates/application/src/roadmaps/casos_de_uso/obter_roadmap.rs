use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::RoadmapId;

use crate::compartilhado::ErroAplicacao;
use crate::roadmaps::leitura::DetalhesRoadmap;
use crate::roadmaps::portas::ConsultaRoadmaps;

pub struct ObterRoadmap {
    consulta: Arc<dyn ConsultaRoadmaps>,
}

impl ObterRoadmap {
    pub fn new(consulta: Arc<dyn ConsultaRoadmaps>) -> Self {
        Self { consulta }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        roadmap_id: RoadmapId,
    ) -> Result<DetalhesRoadmap, ErroAplicacao> {
        self.consulta
            .buscar(usuario_id, roadmap_id)
            .await?
            .ok_or(ErroAplicacao::RoadmapNaoEncontrado)
    }
}
