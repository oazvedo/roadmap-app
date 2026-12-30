use super::{AvaliacaoSkill, OrigemStatusSkill, StatusSkill};
use crate::roadmaps::{ErroTrilha, StatusFase, StatusRoadmap};

/// A avaliação da skill e a que ela tinha antes da última mudança da pessoa (RF-07).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoricoDaSkill {
    pub atual: AvaliacaoSkill,
    pub anterior: Option<AvaliacaoSkill>,
}

impl HistoricoDaSkill {
    pub fn marcar_manualmente(&mut self, status: StatusSkill) {
        if self.atual.origem == OrigemStatusSkill::User && self.atual.status == status {
            return;
        }
        self.anterior = Some(self.atual);
        self.atual.marcar_manualmente(status);
    }

    pub fn desfazer(&mut self) {
        if let Some(anterior) = self.anterior.take() {
            self.atual = anterior;
        }
    }
}

pub fn permitir_mudanca_de_status(fase: StatusFase, roadmap: StatusRoadmap) -> Result<(), ErroTrilha> {
    if roadmap == StatusRoadmap::Archived {
        return Err(ErroTrilha::RoadmapEncerrado);
    }
    match fase {
        StatusFase::Accepted | StatusFase::InProgress | StatusFase::Completed => Ok(()),
        StatusFase::Proposed | StatusFase::Rejected => Err(ErroTrilha::StatusNaoPermite),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn historico(origem: OrigemStatusSkill) -> HistoricoDaSkill {
        HistoricoDaSkill {
            atual: AvaliacaoSkill {
                status: StatusSkill::InProgress,
                origem,
                sugestao_da_ia: Some(StatusSkill::Mastered),
            },
            anterior: None,
        }
    }

    #[test]
    fn ca_07_3_desfazer_devolve_status_origem_e_sugestao() {
        for origem in [
            OrigemStatusSkill::Default,
            OrigemStatusSkill::Ai,
            OrigemStatusSkill::Evidence,
        ] {
            let original = historico(origem);
            let mut skill = original;

            skill.marcar_manualmente(StatusSkill::Missing);
            assert_eq!(skill.atual.origem, OrigemStatusSkill::User);
            assert_eq!(skill.anterior, Some(original.atual));

            skill.desfazer();
            assert_eq!(skill, original);
        }
    }

    #[test]
    fn repetir_o_status_marcado_pela_pessoa_nao_muda_nada() {
        let mut skill = historico(OrigemStatusSkill::Ai);
        skill.marcar_manualmente(StatusSkill::Mastered);
        let marcada = skill;

        skill.marcar_manualmente(StatusSkill::Mastered);

        assert_eq!(skill, marcada);
    }

    #[test]
    fn desfazer_tem_um_nivel_so() {
        let mut skill = historico(OrigemStatusSkill::Default);
        skill.marcar_manualmente(StatusSkill::Mastered);
        let primeira = skill.atual;
        skill.marcar_manualmente(StatusSkill::Missing);

        skill.desfazer();
        skill.desfazer();

        assert_eq!(skill.atual, primeira);
        assert_eq!(skill.anterior, None);
    }

    #[test]
    fn so_muda_o_status_em_fase_aceita_de_roadmap_nao_arquivado() {
        use StatusFase::{Accepted, Completed, InProgress, Proposed, Rejected};

        for fase in [Accepted, InProgress, Completed] {
            for roadmap in [StatusRoadmap::Active, StatusRoadmap::Completed] {
                assert_eq!(permitir_mudanca_de_status(fase, roadmap), Ok(()));
            }
            assert_eq!(
                permitir_mudanca_de_status(fase, StatusRoadmap::Archived),
                Err(ErroTrilha::RoadmapEncerrado)
            );
        }
        for fase in [Proposed, Rejected] {
            assert_eq!(
                permitir_mudanca_de_status(fase, StatusRoadmap::Active),
                Err(ErroTrilha::StatusNaoPermite)
            );
        }
    }
}
