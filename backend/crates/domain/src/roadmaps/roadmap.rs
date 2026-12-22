use time::OffsetDateTime;
use uuid::Uuid;

use super::{AutorFase, DadosFase, ErroConteudoRoadmap, Fase, PedidoRoadmap};
use crate::compartilhado::UsuarioId;
use crate::ia::ProvedorLlm;

const MINIMO_FASES: usize = 3;
const MAXIMO_FASES: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RoadmapId(Uuid);

impl RoadmapId {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn para_uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for RoadmapId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusRoadmap {
    Draft,
    Active,
    Completed,
    Archived,
}

impl StatusRoadmap {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Completed => "completed",
            Self::Archived => "archived",
        }
    }

    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto {
            "draft" => Some(Self::Draft),
            "active" => Some(Self::Active),
            "completed" => Some(Self::Completed),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrigemGeracao {
    pub provedor: ProvedorLlm,
    pub modelo: String,
    pub versao_prompt: String,
}

#[derive(Debug, Clone)]
pub struct Roadmap {
    id: RoadmapId,
    usuario_id: UsuarioId,
    pedido: PedidoRoadmap,
    origem: OrigemGeracao,
    status: StatusRoadmap,
    fases: Vec<Fase>,
    criado_em: OffsetDateTime,
}

impl Roadmap {
    /// Monta o rascunho gerado pela IA; qualquer fase fora das regras recusa o roadmap inteiro.
    pub fn novo(
        usuario_id: UsuarioId,
        pedido: PedidoRoadmap,
        origem: OrigemGeracao,
        dados_das_fases: Vec<DadosFase>,
        agora: OffsetDateTime,
    ) -> Result<Self, ErroConteudoRoadmap> {
        if !(MINIMO_FASES..=MAXIMO_FASES).contains(&dados_das_fases.len()) {
            return Err(ErroConteudoRoadmap::QuantidadeDeFases);
        }
        let mut fases = Vec::new();
        for (posicao, dados) in dados_das_fases.into_iter().enumerate() {
            fases.push(Fase::nova(posicao + 1, dados, AutorFase::Ia)?);
        }
        Ok(Self {
            id: RoadmapId::new(),
            usuario_id,
            pedido,
            origem,
            status: StatusRoadmap::Draft,
            fases,
            criado_em: agora,
        })
    }

    pub fn id(&self) -> RoadmapId {
        self.id
    }

    pub fn usuario_id(&self) -> UsuarioId {
        self.usuario_id
    }

    pub fn pedido(&self) -> &PedidoRoadmap {
        &self.pedido
    }

    pub fn origem(&self) -> &OrigemGeracao {
        &self.origem
    }

    pub fn status(&self) -> StatusRoadmap {
        self.status
    }

    pub fn fases(&self) -> &[Fase] {
        &self.fases
    }

    pub fn criado_em(&self) -> OffsetDateTime {
        self.criado_em
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::roadmaps::{EntradaPedidoRoadmap, Skill, Tarefa, TipoSkill, TipoTarefa};

    fn skill(nome: &str, tipo: TipoSkill) -> Skill {
        Skill {
            nome: nome.to_string(),
            tipo,
            categoria: None,
            tarefas: vec![0],
        }
    }

    fn fase() -> DadosFase {
        let tarefa = Tarefa {
            titulo: "Conduzir uma revisão de código".to_string(),
            tipo: TipoTarefa::Practice,
            obrigatoria: true,
        };
        DadosFase {
            titulo: "Fundamentos".to_string(),
            objetivo: "Liderar tecnicamente".to_string(),
            semanas_estimadas: Some(6),
            topicos: vec!["Arquitetura".to_string(); 3],
            tarefas: vec![tarefa; 3],
            skills: vec![
                skill("Design de sistemas", TipoSkill::Hard),
                skill("Testes", TipoSkill::Hard),
                skill("Feedback", TipoSkill::Soft),
            ],
        }
    }

    fn criar(fases: Vec<DadosFase>) -> Result<Roadmap, ErroConteudoRoadmap> {
        let entrada = EntradaPedidoRoadmap {
            cargo_atual: "Pleno",
            cargo_alvo: "Tech Lead",
            anos_experiencia: None,
            stack: &[],
            horas_por_semana: None,
            prazo: None,
            objetivos: None,
        };
        let pedido = PedidoRoadmap::new(entrada, OffsetDateTime::UNIX_EPOCH.date()).unwrap();
        let origem = OrigemGeracao {
            provedor: ProvedorLlm::Anthropic,
            modelo: "modelo".to_string(),
            versao_prompt: "v1".to_string(),
        };
        Roadmap::novo(
            UsuarioId::new(),
            pedido,
            origem,
            fases,
            OffsetDateTime::UNIX_EPOCH,
        )
    }

    fn erro_da_segunda_fase(alterar: fn(&mut DadosFase)) -> ErroConteudoRoadmap {
        let mut fases = vec![fase(), fase(), fase()];
        alterar(&mut fases[1]);
        criar(fases).unwrap_err()
    }

    #[test]
    fn ca_03_8_nasce_em_rascunho_com_fases_numeradas() {
        let roadmap = criar(vec![fase(), fase(), fase()]).unwrap();

        assert_eq!(roadmap.status(), StatusRoadmap::Draft);
        assert_eq!(roadmap.fases()[2].ordem(), 3);
        assert_eq!(roadmap.fases()[0].skills().len(), 3);
    }

    #[test]
    fn exige_de_3_a_8_fases() {
        for quantidade in [2, 9] {
            let mut fases = Vec::new();
            for _ in 0..quantidade {
                fases.push(fase());
            }

            assert_eq!(criar(fases).unwrap_err(), ErroConteudoRoadmap::QuantidadeDeFases);
        }
    }

    #[test]
    fn recusa_fase_fora_das_regras() {
        let quantidade = |campo| ErroConteudoRoadmap::Quantidade { fase: 2, campo };

        assert_eq!(
            erro_da_segunda_fase(|f| f.topicos.truncate(2)),
            quantidade("tópicos")
        );
        assert_eq!(
            erro_da_segunda_fase(|f| f.tarefas.truncate(2)),
            quantidade("tarefas")
        );
        assert_eq!(
            erro_da_segunda_fase(|f| f.skills.truncate(2)),
            quantidade("skills")
        );
        assert_eq!(
            erro_da_segunda_fase(|f| f.semanas_estimadas = Some(53)),
            quantidade("semanas")
        );
        assert_eq!(
            erro_da_segunda_fase(|f| f.titulo = " ".to_string()),
            ErroConteudoRoadmap::Texto {
                fase: 2,
                campo: "título"
            }
        );
        assert_eq!(
            erro_da_segunda_fase(|f| f.skills[2].tipo = TipoSkill::Hard),
            ErroConteudoRoadmap::SemSkillComportamental { fase: 2 }
        );
        assert_eq!(
            erro_da_segunda_fase(|f| f.skills[1].nome = "FEEDBACK".to_string()),
            ErroConteudoRoadmap::SkillRepetida { fase: 2 }
        );
        assert_eq!(
            erro_da_segunda_fase(|f| f.skills[0].tarefas = vec![3]),
            ErroConteudoRoadmap::TarefaInexistente { fase: 2 }
        );
    }
}
