use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::ErroTrilha;

use crate::compartilhado::{ErroAplicacao, RequisicaoPagina, ResultadoPaginado};
use crate::skills::leitura::SkillDaFase;
use crate::skills::portas::{FaseDoRoadmap, RepositorioSkills};

pub struct ListarSkills {
    skills: Arc<dyn RepositorioSkills>,
}

impl ListarSkills {
    pub fn new(skills: Arc<dyn RepositorioSkills>) -> Self {
        Self { skills }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        fase: FaseDoRoadmap,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<SkillDaFase>, ErroAplicacao> {
        match self.skills.listar(usuario_id, fase, pagina).await? {
            Some(skills) => Ok(skills),
            None => Err(ErroTrilha::FaseNaoEncontrada.into()),
        }
    }
}
