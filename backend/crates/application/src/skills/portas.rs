use async_trait::async_trait;
use domain::compartilhado::UsuarioId;
use domain::roadmaps::{FaseId, RoadmapId};
use domain::skills::StatusSkill;

use crate::compartilhado::{ErroRepositorio, RequisicaoPagina, ResultadoPaginado};
use crate::skills::leitura::SkillDaFase;

#[derive(Debug, Clone, Copy)]
pub struct FaseDoRoadmap {
    pub roadmap_id: RoadmapId,
    pub fase_id: FaseId,
}

/// Só enxerga as skills da própria pessoa (RNF-09). `None`: a fase não existe para ela.
#[async_trait]
pub trait RepositorioSkills: Send + Sync {
    /// Técnicas antes das comportamentais, depois por nome.
    async fn listar(
        &self,
        usuario_id: UsuarioId,
        fase: FaseDoRoadmap,
        pagina: RequisicaoPagina,
    ) -> Result<Option<ResultadoPaginado<SkillDaFase>>, ErroRepositorio>;
    async fn status_da_fase(
        &self,
        usuario_id: UsuarioId,
        fase: FaseDoRoadmap,
    ) -> Result<Option<Vec<StatusSkill>>, ErroRepositorio>;
}
