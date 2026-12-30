use application::roadmaps::leitura::{
    DetalhesFase, DetalhesRoadmap, DetalhesSkill, DetalhesTarefa, ResumoRoadmap,
};
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RespostaResumoRoadmap {
    id: Uuid,
    current_role: String,
    target_role: String,
    status: String,
    phase_count: i64,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
}

impl From<ResumoRoadmap> for RespostaResumoRoadmap {
    fn from(resumo: ResumoRoadmap) -> Self {
        Self {
            id: resumo.id,
            current_role: resumo.cargo_atual,
            target_role: resumo.cargo_alvo,
            status: resumo.status,
            phase_count: resumo.total_de_fases,
            created_at: resumo.criado_em,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RespostaRoadmap {
    id: Uuid,
    current_role: String,
    target_role: String,
    experience_years: Option<i16>,
    current_stack: Vec<String>,
    weekly_hours: Option<i16>,
    target_date: Option<String>,
    goals: Option<String>,
    status: String,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    phases: Vec<RespostaFase>,
}

impl From<DetalhesRoadmap> for RespostaRoadmap {
    fn from(roadmap: DetalhesRoadmap) -> Self {
        let mut phases = Vec::new();
        for fase in roadmap.fases {
            phases.push(fase.into());
        }
        Self {
            id: roadmap.id,
            current_role: roadmap.cargo_atual,
            target_role: roadmap.cargo_alvo,
            experience_years: roadmap.anos_experiencia,
            current_stack: roadmap.stack,
            weekly_hours: roadmap.horas_por_semana,
            target_date: roadmap.prazo.map(|prazo| prazo.to_string()),
            goals: roadmap.objetivos,
            status: roadmap.status,
            created_at: roadmap.criado_em,
            phases,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct RespostaFase {
    id: Uuid,
    order: i16,
    title: String,
    objective: String,
    topics: Vec<String>,
    estimated_weeks: Option<i16>,
    status: String,
    /// Volta no `PUT` da fase, para a API perceber uma edição concorrente.
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
    tasks: Vec<RespostaTarefa>,
    skills: Vec<RespostaSkill>,
}

impl From<DetalhesFase> for RespostaFase {
    fn from(fase: DetalhesFase) -> Self {
        let mut tasks = Vec::new();
        for tarefa in fase.tarefas {
            tasks.push(tarefa.into());
        }
        let mut skills = Vec::new();
        for skill in fase.skills {
            skills.push(skill.into());
        }
        Self {
            id: fase.id,
            order: fase.ordem,
            title: fase.titulo,
            objective: fase.objetivo,
            topics: fase.topicos,
            estimated_weeks: fase.semanas_estimadas,
            status: fase.status,
            updated_at: fase.atualizada_em,
            tasks,
            skills,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RespostaTarefa {
    id: Uuid,
    title: String,
    r#type: String,
    is_required: bool,
    status: String,
    origin: Option<String>,
}

impl From<DetalhesTarefa> for RespostaTarefa {
    fn from(tarefa: DetalhesTarefa) -> Self {
        Self {
            id: tarefa.id,
            title: tarefa.titulo,
            r#type: tarefa.tipo,
            is_required: tarefa.obrigatoria,
            status: tarefa.status,
            origin: tarefa.origem,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct RespostaSkill {
    id: Uuid,
    name: String,
    kind: String,
    category: Option<String>,
    status: String,
    task_ids: Vec<Uuid>,
}

impl From<DetalhesSkill> for RespostaSkill {
    fn from(skill: DetalhesSkill) -> Self {
        Self {
            id: skill.id,
            name: skill.nome,
            kind: skill.tipo,
            category: skill.categoria,
            status: skill.status,
            task_ids: skill.tarefas,
        }
    }
}
