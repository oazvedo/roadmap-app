use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::SkillId;
use domain::skills::StatusSkill;

use crate::compartilhado::{ErroAplicacao, Relogio};
use crate::skills::casos_de_uso::alterar_skill::alterar_skill;
use crate::skills::leitura::SkillDaFase;
use crate::skills::portas::RepositorioSkills;

pub struct MudarStatusSkill {
    skills: Arc<dyn RepositorioSkills>,
    relogio: Arc<dyn Relogio>,
}

impl MudarStatusSkill {
    pub fn new(skills: Arc<dyn RepositorioSkills>, relogio: Arc<dyn Relogio>) -> Self {
        Self { skills, relogio }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        skill_id: SkillId,
        status: StatusSkill,
    ) -> Result<SkillDaFase, ErroAplicacao> {
        let aberta = self.skills.abrir(usuario_id, skill_id).await?;
        alterar_skill(aberta, self.relogio.agora(), |historico| {
            historico.marcar_manualmente(status);
        })
        .await
    }
}
