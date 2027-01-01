use application::skills::leitura::SkillDaFase;
use domain::skills::{ResumoDasSkills, StatusSkill};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RespostaSkill {
    id: Uuid,
    name: String,
    kind: String,
    category: Option<String>,
    status: &'static str,
    status_source: &'static str,
    suggested_status: Option<&'static str>,
    progress: u8,
    task_ids: Vec<Uuid>,
    can_undo: bool,
}

impl From<SkillDaFase> for RespostaSkill {
    fn from(skill: SkillDaFase) -> Self {
        let progress = skill.progresso();
        let mut task_ids = Vec::new();
        for tarefa in &skill.tarefas {
            task_ids.push(tarefa.id);
        }
        Self {
            id: skill.id,
            name: skill.nome,
            kind: skill.tipo,
            category: skill.categoria,
            status: skill.historico.atual.status.como_texto(),
            status_source: skill.historico.atual.origem.como_texto(),
            suggested_status: skill.historico.atual.sugestao_da_ia.map(StatusSkill::como_texto),
            progress,
            task_ids,
            can_undo: skill.historico.anterior.is_some(),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct RespostaResumoDasSkills {
    total: usize,
    mastered: usize,
    percentage: u8,
}

impl From<ResumoDasSkills> for RespostaResumoDasSkills {
    fn from(resumo: ResumoDasSkills) -> Self {
        Self {
            total: resumo.total,
            mastered: resumo.dominadas,
            percentage: resumo.percentual,
        }
    }
}
