use super::{OrigemStatusSkill, StatusSkill};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Evidencias {
    pub tarefa_concluida: bool,
    pub nota: bool,
    pub link_validado: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AvaliacaoSkill {
    pub status: StatusSkill,
    pub origem: OrigemStatusSkill,
    pub sugestao_da_ia: Option<StatusSkill>,
}

impl AvaliacaoSkill {
    pub fn marcar_manualmente(&mut self, status: StatusSkill) {
        self.status = status;
        self.origem = OrigemStatusSkill::User;
        self.sugestao_da_ia = None;
    }

    pub fn avaliar_pela_ia(&mut self, proposto: StatusSkill, evidencias: Evidencias) {
        let proposto = limitar_pelas_evidencias(proposto, evidencias);
        match self.origem {
            // O que veio de evidência já foi comprovado: uma nova avaliação não rebaixa.
            OrigemStatusSkill::User | OrigemStatusSkill::Evidence => {
                self.sugestao_da_ia = Some(proposto);
            }
            OrigemStatusSkill::Default | OrigemStatusSkill::Ai => {
                self.status = proposto;
                self.origem = OrigemStatusSkill::Ai;
                self.sugestao_da_ia = None;
            }
        }
    }
}

fn limitar_pelas_evidencias(proposto: StatusSkill, evidencias: Evidencias) -> StatusSkill {
    let ha_evidencia = evidencias.tarefa_concluida || evidencias.nota || evidencias.link_validado;
    if proposto == StatusSkill::Mastered && !ha_evidencia {
        return StatusSkill::InProgress;
    }
    proposto
}

#[cfg(test)]
mod testes {
    use super::*;

    const SEM_EVIDENCIA: Evidencias = Evidencias {
        tarefa_concluida: false,
        nota: false,
        link_validado: false,
    };
    const COM_NOTA: Evidencias = Evidencias {
        nota: true,
        ..SEM_EVIDENCIA
    };
    const TODOS_OS_STATUS: [StatusSkill; 3] = [
        StatusSkill::Missing,
        StatusSkill::InProgress,
        StatusSkill::Mastered,
    ];

    fn avaliacao(status: StatusSkill, origem: OrigemStatusSkill) -> AvaliacaoSkill {
        AvaliacaoSkill {
            status,
            origem,
            sugestao_da_ia: None,
        }
    }

    #[test]
    fn ca_07_3_marcacao_manual_aceita_qualquer_status_e_limpa_a_sugestao() {
        for origem in [
            OrigemStatusSkill::Default,
            OrigemStatusSkill::Ai,
            OrigemStatusSkill::User,
            OrigemStatusSkill::Evidence,
        ] {
            for status in TODOS_OS_STATUS {
                let mut skill = AvaliacaoSkill {
                    sugestao_da_ia: Some(StatusSkill::InProgress),
                    ..avaliacao(StatusSkill::Missing, origem)
                };

                skill.marcar_manualmente(status);

                assert_eq!(skill, avaliacao(status, OrigemStatusSkill::User));
            }
        }
    }

    #[test]
    fn ca_07_2_ia_atualiza_skill_que_a_pessoa_nao_marcou() {
        for origem in [OrigemStatusSkill::Default, OrigemStatusSkill::Ai] {
            for proposto in TODOS_OS_STATUS {
                let mut skill = AvaliacaoSkill {
                    sugestao_da_ia: Some(StatusSkill::Missing),
                    ..avaliacao(StatusSkill::InProgress, origem)
                };

                skill.avaliar_pela_ia(proposto, COM_NOTA);

                assert_eq!(skill, avaliacao(proposto, OrigemStatusSkill::Ai));
            }
        }
    }

    #[test]
    fn ca_07_2_marcacao_manual_resiste_a_ia_e_guarda_a_sugestao() {
        let mut skill = avaliacao(StatusSkill::Missing, OrigemStatusSkill::Default);
        skill.marcar_manualmente(StatusSkill::Mastered);

        skill.avaliar_pela_ia(StatusSkill::Missing, SEM_EVIDENCIA);

        assert_eq!(skill.status, StatusSkill::Mastered);
        assert_eq!(skill.origem, OrigemStatusSkill::User);
        assert_eq!(skill.sugestao_da_ia, Some(StatusSkill::Missing));
    }

    #[test]
    fn ca_07_2_ia_so_sugere_sobre_status_vindo_de_evidencia() {
        for proposto in TODOS_OS_STATUS {
            let mut skill = avaliacao(StatusSkill::InProgress, OrigemStatusSkill::Evidence);

            skill.avaliar_pela_ia(proposto, COM_NOTA);

            assert_eq!(skill.status, StatusSkill::InProgress);
            assert_eq!(skill.origem, OrigemStatusSkill::Evidence);
            assert_eq!(skill.sugestao_da_ia, Some(proposto));
        }
    }

    #[test]
    fn ca_07_2_sem_evidencia_a_ia_nao_leva_a_dominada() {
        let mut automatica = avaliacao(StatusSkill::Missing, OrigemStatusSkill::Default);
        automatica.avaliar_pela_ia(StatusSkill::Mastered, SEM_EVIDENCIA);
        assert_eq!(
            automatica,
            avaliacao(StatusSkill::InProgress, OrigemStatusSkill::Ai)
        );

        let mut manual = avaliacao(StatusSkill::Missing, OrigemStatusSkill::User);
        manual.avaliar_pela_ia(StatusSkill::Mastered, SEM_EVIDENCIA);
        assert_eq!(manual.status, StatusSkill::Missing);
        assert_eq!(manual.sugestao_da_ia, Some(StatusSkill::InProgress));
    }

    #[test]
    fn ca_07_2_qualquer_fonte_de_evidencia_permite_dominada() {
        for evidencias in [
            Evidencias {
                tarefa_concluida: true,
                ..SEM_EVIDENCIA
            },
            COM_NOTA,
            Evidencias {
                link_validado: true,
                ..SEM_EVIDENCIA
            },
        ] {
            let mut skill = avaliacao(StatusSkill::Missing, OrigemStatusSkill::Default);

            skill.avaliar_pela_ia(StatusSkill::Mastered, evidencias);

            assert_eq!(skill.status, StatusSkill::Mastered, "{evidencias:?}");
        }
    }
}
