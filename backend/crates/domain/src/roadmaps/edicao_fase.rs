use std::collections::HashSet;
use std::hash::Hash;

use uuid::Uuid;

use super::{AutorFase, DadosFase, ErroConteudoRoadmap, Fase, TarefaId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SkillId(Uuid);

impl SkillId {
    pub fn para_uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for SkillId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

/// Um id por tarefa e por skill, na mesma ordem dos dados; `None` nos itens novos.
pub struct EntradaEdicaoFase {
    pub dados: DadosFase,
    pub ids_das_tarefas: Vec<Option<TarefaId>>,
    pub ids_das_skills: Vec<Option<SkillId>>,
}

/// O conteúdo que a pessoa escreveu. Os itens com id são mantidos; os que faltam saem da fase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdicaoFase {
    conteudo: Fase,
    ids_das_tarefas: Vec<Option<TarefaId>>,
    ids_das_skills: Vec<Option<SkillId>>,
}

impl EdicaoFase {
    pub fn nova(ordem: usize, entrada: EntradaEdicaoFase) -> Result<Self, ErroConteudoRoadmap> {
        if tem_repetido(&entrada.ids_das_tarefas) || tem_repetido(&entrada.ids_das_skills) {
            return Err(ErroConteudoRoadmap::ItemRepetido { fase: ordem });
        }
        Ok(Self {
            conteudo: Fase::nova(ordem, entrada.dados, AutorFase::Pessoa)?,
            ids_das_tarefas: entrada.ids_das_tarefas,
            ids_das_skills: entrada.ids_das_skills,
        })
    }

    /// A fase que a IA escreveu: tudo é novo, e valem as quantidades exigidas dela.
    pub fn da_ia(ordem: usize, dados: DadosFase) -> Result<Self, ErroConteudoRoadmap> {
        Ok(Self {
            ids_das_tarefas: vec![None; dados.tarefas.len()],
            ids_das_skills: vec![None; dados.skills.len()],
            conteudo: Fase::nova(ordem, dados, AutorFase::Ia)?,
        })
    }

    pub fn conteudo(&self) -> &Fase {
        &self.conteudo
    }

    pub fn ids_das_tarefas(&self) -> &[Option<TarefaId>] {
        &self.ids_das_tarefas
    }

    pub fn ids_das_skills(&self) -> &[Option<SkillId>] {
        &self.ids_das_skills
    }
}

fn tem_repetido<Id: Copy + Eq + Hash>(ids: &[Option<Id>]) -> bool {
    let mut vistos = HashSet::new();
    for id in ids.iter().flatten() {
        if !vistos.insert(*id) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::roadmaps::{Skill, Tarefa, TipoSkill, TipoTarefa};

    /// Uma fase com um item de cada tipo, sem soft skill.
    fn entrada() -> EntradaEdicaoFase {
        EntradaEdicaoFase {
            dados: DadosFase {
                titulo: " Liderança ".to_string(),
                objetivo: "Conduzir o time".to_string(),
                semanas_estimadas: None,
                topicos: vec!["Reuniões".to_string()],
                tarefas: vec![Tarefa {
                    titulo: "Conduzir uma retro".to_string(),
                    tipo: TipoTarefa::Practice,
                    obrigatoria: true,
                }],
                skills: vec![Skill {
                    nome: "Planejamento".to_string(),
                    tipo: TipoSkill::Hard,
                    categoria: None,
                    tarefas: vec![0],
                }],
            },
            ids_das_tarefas: vec![None],
            ids_das_skills: vec![None],
        }
    }

    #[test]
    fn a_pessoa_pode_deixar_um_item_de_cada_e_nenhuma_soft_skill() {
        let edicao = EdicaoFase::nova(2, entrada()).unwrap();

        assert_eq!(edicao.conteudo().titulo(), "Liderança");
        assert_eq!(edicao.conteudo().tarefas().len(), 1);
    }

    #[test]
    fn recusa_lista_vazia_e_lista_acima_do_maximo() {
        let mut vazia = entrada();
        vazia.dados.topicos.clear();
        let mut cheia = entrada();
        cheia.dados.topicos = vec!["Tópico".to_string(); 13];

        for entrada in [vazia, cheia] {
            assert_eq!(
                EdicaoFase::nova(2, entrada).unwrap_err(),
                ErroConteudoRoadmap::Quantidade {
                    fase: 2,
                    campo: "tópicos"
                }
            );
        }
    }

    #[test]
    fn recusa_a_mesma_tarefa_duas_vezes() {
        let mut repetida = entrada();
        let id = Some(TarefaId::from(Uuid::new_v4()));
        repetida.dados.tarefas.push(repetida.dados.tarefas[0].clone());
        repetida.ids_das_tarefas = vec![id, id];

        assert_eq!(
            EdicaoFase::nova(2, repetida).unwrap_err(),
            ErroConteudoRoadmap::ItemRepetido { fase: 2 }
        );
    }
}
