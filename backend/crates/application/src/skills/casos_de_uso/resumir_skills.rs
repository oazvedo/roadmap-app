use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::ErroTrilha;
use domain::skills::ResumoDasSkills;

use crate::compartilhado::ErroAplicacao;
use crate::skills::portas::{FaseDoRoadmap, RepositorioSkills};

pub struct ResumirSkills {
    skills: Arc<dyn RepositorioSkills>,
}

impl ResumirSkills {
    pub fn new(skills: Arc<dyn RepositorioSkills>) -> Self {
        Self { skills }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        fase: FaseDoRoadmap,
    ) -> Result<ResumoDasSkills, ErroAplicacao> {
        match self.skills.status_da_fase(usuario_id, fase).await? {
            Some(status) => Ok(ResumoDasSkills::a_partir_de(&status)),
            None => Err(ErroTrilha::FaseNaoEncontrada.into()),
        }
    }
}
