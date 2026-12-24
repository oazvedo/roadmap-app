use std::ops::RangeInclusive;

use super::ErroConteudoRoadmap;
use super::texto::limpar;

const MAXIMO_TITULO_FASE: usize = 160;
const MAXIMO_OBJETIVO: usize = 2000;
const MAXIMO_TOPICO: usize = 120;
pub(super) const MAXIMO_TITULO_TAREFA: usize = 200;
const MAXIMO_NOME_SKILL: usize = 160;
const MAXIMO_SEMANAS: u8 = 52;
const MINIMO_ITENS_DA_IA: usize = 3;
const MINIMO_ITENS_DA_PESSOA: usize = 1;
const MAXIMO_TOPICOS: usize = 12;
pub(super) const MAXIMO_TAREFAS: usize = 15;
const MAXIMO_SKILLS: usize = 12;

/// Quem escreveu a fase: da IA se exige mais do que da pessoa (RF-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutorFase {
    Ia,
    Pessoa,
}

impl AutorFase {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Ia => "ai",
            Self::Pessoa => "user",
        }
    }

    fn minimo_de_itens(self) -> usize {
        match self {
            Self::Ia => MINIMO_ITENS_DA_IA,
            Self::Pessoa => MINIMO_ITENS_DA_PESSOA,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusFase {
    Proposed,
    Accepted,
    InProgress,
    Completed,
    Rejected,
}

impl StatusFase {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Accepted => "accepted",
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Rejected => "rejected",
        }
    }

    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto {
            "proposed" => Some(Self::Proposed),
            "accepted" => Some(Self::Accepted),
            "in_progress" => Some(Self::InProgress),
            "completed" => Some(Self::Completed),
            "rejected" => Some(Self::Rejected),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoTarefa {
    Study,
    Project,
    Practice,
    Reading,
    Leadership,
    Other,
}

impl TipoTarefa {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Study => "study",
            Self::Project => "project",
            Self::Practice => "practice",
            Self::Reading => "reading",
            Self::Leadership => "leadership",
            Self::Other => "other",
        }
    }

    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto {
            "study" => Some(Self::Study),
            "project" => Some(Self::Project),
            "practice" => Some(Self::Practice),
            "reading" => Some(Self::Reading),
            "leadership" => Some(Self::Leadership),
            "other" => Some(Self::Other),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoSkill {
    Hard,
    Soft,
}

impl TipoSkill {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Hard => "hard",
            Self::Soft => "soft",
        }
    }

    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto {
            "hard" => Some(Self::Hard),
            "soft" => Some(Self::Soft),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoriaSkill {
    Technical,
    Architecture,
    Leadership,
    Communication,
    Process,
    Other,
}

impl CategoriaSkill {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Technical => "technical",
            Self::Architecture => "architecture",
            Self::Leadership => "leadership",
            Self::Communication => "communication",
            Self::Process => "process",
            Self::Other => "other",
        }
    }

    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto {
            "technical" => Some(Self::Technical),
            "architecture" => Some(Self::Architecture),
            "leadership" => Some(Self::Leadership),
            "communication" => Some(Self::Communication),
            "process" => Some(Self::Process),
            "other" => Some(Self::Other),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tarefa {
    pub titulo: String,
    pub tipo: TipoTarefa,
    pub obrigatoria: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub nome: String,
    pub tipo: TipoSkill,
    pub categoria: Option<CategoriaSkill>,
    /// Posições, a partir de zero, das tarefas da mesma fase que fazem a skill avançar.
    pub tarefas: Vec<usize>,
}

pub struct DadosFase {
    pub titulo: String,
    pub objetivo: String,
    pub semanas_estimadas: Option<u8>,
    pub topicos: Vec<String>,
    pub tarefas: Vec<Tarefa>,
    pub skills: Vec<Skill>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fase {
    ordem: usize,
    titulo: String,
    objetivo: String,
    semanas_estimadas: Option<u8>,
    topicos: Vec<String>,
    tarefas: Vec<Tarefa>,
    skills: Vec<Skill>,
}

impl Fase {
    pub fn nova(ordem: usize, dados: DadosFase, autor: AutorFase) -> Result<Self, ErroConteudoRoadmap> {
        if let Some(semanas) = dados.semanas_estimadas
            && !(1..=MAXIMO_SEMANAS).contains(&semanas)
        {
            return Err(ErroConteudoRoadmap::Quantidade {
                fase: ordem,
                campo: "semanas",
            });
        }
        let minimo = autor.minimo_de_itens();
        conferir_quantidade(ordem, "tópicos", dados.topicos.len(), minimo..=MAXIMO_TOPICOS)?;
        conferir_quantidade(ordem, "tarefas", dados.tarefas.len(), minimo..=MAXIMO_TAREFAS)?;
        conferir_quantidade(ordem, "skills", dados.skills.len(), minimo..=MAXIMO_SKILLS)?;

        let mut topicos = Vec::new();
        for topico in &dados.topicos {
            topicos.push(exigir_texto(ordem, "tópico", topico, MAXIMO_TOPICO)?);
        }
        let mut tarefas = Vec::new();
        for mut tarefa in dados.tarefas {
            tarefa.titulo = exigir_texto(ordem, "título da tarefa", &tarefa.titulo, MAXIMO_TITULO_TAREFA)?;
            tarefas.push(tarefa);
        }

        let skills = validar_skills(ordem, dados.skills, tarefas.len())?;
        if autor == AutorFase::Ia && !tem_comportamental(&skills) {
            return Err(ErroConteudoRoadmap::SemSkillComportamental { fase: ordem });
        }

        Ok(Self {
            ordem,
            titulo: exigir_texto(ordem, "título", &dados.titulo, MAXIMO_TITULO_FASE)?,
            objetivo: exigir_texto(ordem, "objetivo", &dados.objetivo, MAXIMO_OBJETIVO)?,
            semanas_estimadas: dados.semanas_estimadas,
            topicos,
            skills,
            tarefas,
        })
    }

    pub fn ordem(&self) -> usize {
        self.ordem
    }

    pub fn titulo(&self) -> &str {
        &self.titulo
    }

    pub fn objetivo(&self) -> &str {
        &self.objetivo
    }

    pub fn semanas_estimadas(&self) -> Option<u8> {
        self.semanas_estimadas
    }

    pub fn topicos(&self) -> &[String] {
        &self.topicos
    }

    pub fn tarefas(&self) -> &[Tarefa] {
        &self.tarefas
    }

    pub fn skills(&self) -> &[Skill] {
        &self.skills
    }
}

fn conferir_quantidade(
    fase: usize,
    campo: &'static str,
    quantidade: usize,
    limites: RangeInclusive<usize>,
) -> Result<(), ErroConteudoRoadmap> {
    if !limites.contains(&quantidade) {
        return Err(ErroConteudoRoadmap::Quantidade { fase, campo });
    }
    Ok(())
}

fn exigir_texto(
    fase: usize,
    campo: &'static str,
    texto: &str,
    maximo: usize,
) -> Result<String, ErroConteudoRoadmap> {
    match limpar(texto, maximo) {
        Some(texto) => Ok(texto),
        None => Err(ErroConteudoRoadmap::Texto { fase, campo }),
    }
}

fn validar_skills(
    fase: usize,
    skills: Vec<Skill>,
    total_de_tarefas: usize,
) -> Result<Vec<Skill>, ErroConteudoRoadmap> {
    let mut validadas: Vec<Skill> = Vec::new();
    for mut skill in skills {
        skill.nome = exigir_texto(fase, "nome da skill", &skill.nome, MAXIMO_NOME_SKILL)?;
        let nome = skill.nome.to_lowercase();
        for anterior in &validadas {
            if anterior.nome.to_lowercase() == nome {
                return Err(ErroConteudoRoadmap::SkillRepetida { fase });
            }
        }
        skill.tarefas.sort_unstable();
        skill.tarefas.dedup();
        if skill
            .tarefas
            .last()
            .is_some_and(|ultima| *ultima >= total_de_tarefas)
        {
            return Err(ErroConteudoRoadmap::TarefaInexistente { fase });
        }
        validadas.push(skill);
    }
    Ok(validadas)
}

fn tem_comportamental(skills: &[Skill]) -> bool {
    skills.iter().any(|skill| skill.tipo == TipoSkill::Soft)
}
