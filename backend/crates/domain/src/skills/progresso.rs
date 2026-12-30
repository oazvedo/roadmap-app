use super::StatusSkill;
use crate::roadmaps::StatusTarefa;

const CEM_POR_CENTO: u8 = 100;

pub fn progresso_da_skill(status: StatusSkill, tarefas_ligadas: &[StatusTarefa]) -> u8 {
    if status == StatusSkill::Mastered {
        return CEM_POR_CENTO;
    }
    let mut consideradas = 0;
    let mut concluidas = 0;
    for tarefa in tarefas_ligadas {
        match tarefa {
            StatusTarefa::Done => {
                concluidas += 1;
                consideradas += 1;
            }
            StatusTarefa::Todo | StatusTarefa::InProgress => consideradas += 1,
            StatusTarefa::Skipped => {}
        }
    }
    percentual(concluidas, consideradas)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResumoDasSkills {
    pub total: usize,
    pub dominadas: usize,
    pub percentual: u8,
}

impl ResumoDasSkills {
    pub fn a_partir_de(status_das_skills: &[StatusSkill]) -> Self {
        let total = status_das_skills.len();
        let mut dominadas = 0;
        for status in status_das_skills {
            if *status == StatusSkill::Mastered {
                dominadas += 1;
            }
        }
        Self {
            total,
            dominadas,
            percentual: percentual(dominadas, total),
        }
    }
}

/// Arredonda para o inteiro mais próximo, com a metade para cima.
fn percentual(parte: usize, total: usize) -> u8 {
    if total == 0 {
        return 0;
    }
    let arredondado = (parte * 200 + total) / (total * 2);
    u8::try_from(arredondado).unwrap_or(CEM_POR_CENTO)
}

#[cfg(test)]
mod testes {
    use super::*;
    use StatusTarefa::{Done, InProgress, Skipped, Todo};

    #[test]
    fn ca_07_5_progresso_e_concluidas_sobre_as_ligadas_nao_dispensadas() {
        let casos: [(&[StatusTarefa], u8); 6] = [
            (&[Done, Done, Done, Todo], 75),
            (&[Done, Todo, InProgress], 33),
            (&[Done, Done, Todo], 67),
            (&[Done, Todo, Todo, Todo, Todo, Todo, Todo, Todo], 13),
            (&[Done, Skipped], 100),
            (&[Todo, InProgress], 0),
        ];
        for (tarefas, esperado) in casos {
            for status in [StatusSkill::Missing, StatusSkill::InProgress] {
                assert_eq!(progresso_da_skill(status, tarefas), esperado, "{tarefas:?}");
            }
        }
    }

    #[test]
    fn ca_07_5_sem_tarefa_que_conte_o_progresso_e_zero() {
        assert_eq!(progresso_da_skill(StatusSkill::Missing, &[]), 0);
        assert_eq!(
            progresso_da_skill(StatusSkill::InProgress, &[Skipped, Skipped]),
            0
        );
    }

    #[test]
    fn ca_07_6_skill_dominada_mostra_sempre_cem() {
        let casos: [&[StatusTarefa]; 3] = [&[], &[Todo, Todo], &[Skipped]];
        for tarefas in casos {
            assert_eq!(progresso_da_skill(StatusSkill::Mastered, tarefas), 100);
        }
    }

    #[test]
    fn ca_07_4_resume_as_skills_dominadas_da_fase() {
        let mut status = vec![StatusSkill::Mastered; 4];
        status.extend([StatusSkill::InProgress; 2]);
        status.extend([StatusSkill::Missing; 3]);

        assert_eq!(
            ResumoDasSkills::a_partir_de(&status),
            ResumoDasSkills {
                total: 9,
                dominadas: 4,
                percentual: 44
            }
        );
    }

    #[test]
    fn ca_07_4_fase_sem_skills_tem_zero_por_cento() {
        assert_eq!(
            ResumoDasSkills::a_partir_de(&[]),
            ResumoDasSkills {
                total: 0,
                dominadas: 0,
                percentual: 0
            }
        );
    }
}
