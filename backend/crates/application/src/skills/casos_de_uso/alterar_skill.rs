use domain::skills::{HistoricoDaSkill, permitir_mudanca_de_status};
use time::OffsetDateTime;

use crate::compartilhado::ErroAplicacao;
use crate::skills::leitura::SkillDaFase;
use crate::skills::portas::SkillAberta;

pub async fn alterar_skill(
    aberta: Option<Box<dyn SkillAberta>>,
    agora: OffsetDateTime,
    mudanca: impl FnOnce(&mut HistoricoDaSkill) + Send,
) -> Result<SkillDaFase, ErroAplicacao> {
    let Some(aberta) = aberta else {
        return Err(ErroAplicacao::SkillNaoEncontrada);
    };
    let (fase, roadmap) = aberta.situacao();
    permitir_mudanca_de_status(fase, roadmap)?;

    let mut skill = aberta.skill();
    let original = skill.historico;
    mudanca(&mut skill.historico);
    if skill.historico != original {
        aberta.salvar(skill.historico, agora).await?;
    }
    Ok(skill)
}
