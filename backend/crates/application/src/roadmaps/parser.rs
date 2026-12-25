use domain::bloqueios::ErroDeteccao;
use domain::roadmaps::{
    CategoriaSkill, DadosFase, ErroConteudoRoadmap, Skill, Tarefa, TipoSkill, TipoTarefa,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroSaida {
    #[error("a resposta não é um JSON válido")]
    JsonInvalido,
    #[error("o JSON não segue o formato pedido: {0}")]
    ForaDoFormato(String),
    #[error(transparent)]
    ForaDasRegras(#[from] ErroConteudoRoadmap),
    #[error(transparent)]
    BloqueiosForaDasRegras(#[from] ErroDeteccao),
}

impl ErroSaida {
    /// O status gravado no registro de uso.
    pub fn codigo(&self) -> &'static str {
        match self {
            Self::JsonInvalido => "invalid_output",
            _ => "schema_violation",
        }
    }
}

/// O formato que o schema do prompt pede à IA (contrato externo, em inglês).
#[derive(Deserialize)]
struct Resposta {
    phases: Vec<FaseDaResposta>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FaseDaResposta {
    title: String,
    objective: String,
    estimated_weeks: Option<u8>,
    topics: Vec<String>,
    tasks: Vec<TarefaDaResposta>,
    skills: Vec<SkillDaResposta>,
}

#[derive(Deserialize)]
struct TarefaDaResposta {
    title: String,
    r#type: TipoDeTarefa,
    required: Option<bool>,
}

#[derive(Deserialize)]
struct SkillDaResposta {
    name: String,
    kind: TipoDeSkill,
    category: Option<Categoria>,
    #[serde(default)]
    tasks: Vec<usize>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum TipoDeTarefa {
    Study,
    Project,
    Practice,
    Reading,
    Leadership,
    Other,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum TipoDeSkill {
    Hard,
    Soft,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Categoria {
    Technical,
    Architecture,
    Leadership,
    Communication,
    Process,
    Other,
}

pub fn interpretar(texto: &str) -> Result<Vec<DadosFase>, ErroSaida> {
    let resposta: Resposta = ler_objeto(texto)?;

    let mut fases = Vec::new();
    for fase in resposta.phases {
        fases.push(converter_fase(fase));
    }
    Ok(fases)
}

pub fn interpretar_fase(texto: &str) -> Result<DadosFase, ErroSaida> {
    Ok(converter_fase(ler_objeto(texto)?))
}

/// Aceita texto ou cerca de Markdown em volta do objeto. As regras de negócio ficam no domínio.
pub(crate) fn ler_objeto<T: DeserializeOwned>(texto: &str) -> Result<T, ErroSaida> {
    let (Some(inicio), Some(fim)) = (texto.find('{'), texto.rfind('}')) else {
        return Err(ErroSaida::JsonInvalido);
    };
    let Some(objeto) = texto.get(inicio..=fim) else {
        return Err(ErroSaida::JsonInvalido);
    };
    let valor: Value = serde_json::from_str(objeto).map_err(|_| ErroSaida::JsonInvalido)?;
    serde_json::from_value(valor).map_err(|erro| ErroSaida::ForaDoFormato(erro.to_string()))
}

fn converter_fase(fase: FaseDaResposta) -> DadosFase {
    let mut tarefas = Vec::new();
    for tarefa in fase.tasks {
        tarefas.push(Tarefa {
            titulo: tarefa.title,
            tipo: converter_tipo_de_tarefa(tarefa.r#type),
            obrigatoria: tarefa.required.unwrap_or(true),
        });
    }
    let mut skills = Vec::new();
    for skill in fase.skills {
        skills.push(Skill {
            nome: skill.name,
            tipo: match skill.kind {
                TipoDeSkill::Hard => TipoSkill::Hard,
                TipoDeSkill::Soft => TipoSkill::Soft,
            },
            categoria: skill.category.map(converter_categoria),
            tarefas: skill.tasks,
        });
    }
    DadosFase {
        titulo: fase.title,
        objetivo: fase.objective,
        semanas_estimadas: fase.estimated_weeks,
        topicos: fase.topics,
        tarefas,
        skills,
    }
}

fn converter_tipo_de_tarefa(tipo: TipoDeTarefa) -> TipoTarefa {
    match tipo {
        TipoDeTarefa::Study => TipoTarefa::Study,
        TipoDeTarefa::Project => TipoTarefa::Project,
        TipoDeTarefa::Practice => TipoTarefa::Practice,
        TipoDeTarefa::Reading => TipoTarefa::Reading,
        TipoDeTarefa::Leadership => TipoTarefa::Leadership,
        TipoDeTarefa::Other => TipoTarefa::Other,
    }
}

fn converter_categoria(categoria: Categoria) -> CategoriaSkill {
    match categoria {
        Categoria::Technical => CategoriaSkill::Technical,
        Categoria::Architecture => CategoriaSkill::Architecture,
        Categoria::Leadership => CategoriaSkill::Leadership,
        Categoria::Communication => CategoriaSkill::Communication,
        Categoria::Process => CategoriaSkill::Process,
        Categoria::Other => CategoriaSkill::Other,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const RESPOSTA: &str = r#"{"phases":[{
        "title":"Fundamentos","objective":"Liderar","estimatedWeeks":6,"topics":["Arquitetura"],
        "tasks":[{"title":"Revisar código","type":"practice","required":false}],
        "skills":[{"name":"Feedback","kind":"soft","category":"communication","tasks":[0]}]}]}"#;

    #[test]
    fn le_fases_tarefas_e_skills() {
        let fases = interpretar(RESPOSTA).unwrap();

        assert_eq!(fases[0].titulo, "Fundamentos");
        assert_eq!(fases[0].semanas_estimadas, Some(6));
        assert_eq!(fases[0].tarefas[0].tipo, TipoTarefa::Practice);
        assert!(!fases[0].tarefas[0].obrigatoria);
        assert_eq!(fases[0].skills[0].tipo, TipoSkill::Soft);
        assert_eq!(fases[0].skills[0].categoria, Some(CategoriaSkill::Communication));
        assert_eq!(fases[0].skills[0].tarefas, vec![0]);
    }

    #[test]
    fn ignora_cerca_de_codigo_e_texto_em_volta() {
        let texto = format!("Aqui está:\n```json\n{RESPOSTA}\n```\n");

        assert_eq!(interpretar(&texto).unwrap().len(), 1);
    }

    #[test]
    fn campos_opcionais_podem_faltar() {
        let texto = r#"{"phases":[{"title":"A","objective":"B","topics":[],
            "tasks":[{"title":"C","type":"study"}],"skills":[{"name":"D","kind":"hard"}]}]}"#;

        let fases = interpretar(texto).unwrap();

        assert!(fases[0].tarefas[0].obrigatoria);
        assert_eq!(fases[0].semanas_estimadas, None);
        assert_eq!(fases[0].skills[0].categoria, None);
        assert!(fases[0].skills[0].tarefas.is_empty());
    }

    #[test]
    fn ca_03_4_separa_json_quebrado_de_formato_errado() {
        for texto in ["", "sem json", r#"{"phases":["#, "} {"] {
            assert_eq!(interpretar(texto).err(), Some(ErroSaida::JsonInvalido), "{texto}");
        }
        let tipo_desconhecido = RESPOSTA.replace("practice", "dance");
        for texto in [r#"{"fases":[]}"#, &tipo_desconhecido] {
            let erro = interpretar(texto).err();
            assert!(matches!(erro, Some(ErroSaida::ForaDoFormato(_))), "{texto}");
        }
    }
}
