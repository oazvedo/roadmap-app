use domain::roadmaps::{
    CategoriaSkill, DadosFase, EntradaEdicaoFase, Skill, SkillId, Tarefa, TarefaId, TipoSkill, TipoTarefa,
};
use serde::Deserialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::erros::ErroApi;

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequisicaoEditarFase {
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    #[serde(flatten)]
    pub conteudo: RequisicaoConteudoFase,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequisicaoConteudoFase {
    title: String,
    objective: String,
    estimated_weeks: Option<u8>,
    topics: Vec<String>,
    tasks: Vec<RequisicaoTarefa>,
    skills: Vec<RequisicaoSkill>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct RequisicaoTarefa {
    id: Option<Uuid>,
    title: String,
    r#type: String,
    is_required: bool,
}

#[derive(Deserialize, ToSchema)]
struct RequisicaoSkill {
    id: Option<Uuid>,
    name: String,
    kind: String,
    category: Option<String>,
    /// Posições na lista `tasks`, a partir de 0: uma tarefa nova ainda não tem id.
    #[serde(default)]
    tasks: Vec<usize>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequisicaoOrdemFases {
    pub phase_ids: Vec<Uuid>,
}

impl RequisicaoConteudoFase {
    pub fn para_entrada(self) -> Result<EntradaEdicaoFase, ErroApi> {
        let mut ids_das_tarefas = Vec::new();
        let mut tarefas = Vec::new();
        for tarefa in self.tasks {
            ids_das_tarefas.push(tarefa.id.map(TarefaId::from));
            tarefas.push(tarefa.para_tarefa()?);
        }
        let mut ids_das_skills = Vec::new();
        let mut skills = Vec::new();
        for skill in self.skills {
            ids_das_skills.push(skill.id.map(SkillId::from));
            skills.push(skill.para_skill()?);
        }
        Ok(EntradaEdicaoFase {
            dados: DadosFase {
                titulo: self.title,
                objetivo: self.objective,
                semanas_estimadas: self.estimated_weeks,
                topicos: self.topics,
                tarefas,
                skills,
            },
            ids_das_tarefas,
            ids_das_skills,
        })
    }
}

impl RequisicaoTarefa {
    fn para_tarefa(self) -> Result<Tarefa, ErroApi> {
        Ok(Tarefa {
            titulo: self.title,
            tipo: TipoTarefa::de_texto(&self.r#type).ok_or(ErroApi::CorpoInvalido)?,
            obrigatoria: self.is_required,
        })
    }
}

impl RequisicaoSkill {
    fn para_skill(self) -> Result<Skill, ErroApi> {
        let categoria = match &self.category {
            Some(texto) => Some(CategoriaSkill::de_texto(texto).ok_or(ErroApi::CorpoInvalido)?),
            None => None,
        };
        Ok(Skill {
            nome: self.name,
            tipo: TipoSkill::de_texto(&self.kind).ok_or(ErroApi::CorpoInvalido)?,
            categoria,
            tarefas: self.tasks,
        })
    }
}
