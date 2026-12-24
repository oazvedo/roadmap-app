use time::{Date, Duration};

pub const PERIODO_DA_ANALISE_EM_DIAS: i64 = 14;
pub const MAXIMO_DE_NOTAS_ANALISADAS: i64 = 50;
const MINIMO_DE_NOTAS: u64 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoSemAnalise {
    NotasInsuficientes,
    SemRoadmapAtivo,
    SemChaveDeIa,
}

impl MotivoSemAnalise {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::NotasInsuficientes => "not_enough_notes",
            Self::SemRoadmapAtivo => "no_active_roadmap",
            Self::SemChaveDeIa => "ai_key_required",
        }
    }
}

pub struct CondicoesDaAnalise {
    pub notas_no_periodo: u64,
    pub tem_fase_atual: bool,
    pub tem_chave_de_ia: bool,
}

impl CondicoesDaAnalise {
    /// Havendo mais de um, vale o primeiro da tabela do RF-06.
    pub fn motivo_para_nao_analisar(&self) -> Option<MotivoSemAnalise> {
        if self.notas_no_periodo < MINIMO_DE_NOTAS {
            return Some(MotivoSemAnalise::NotasInsuficientes);
        }
        if !self.tem_fase_atual {
            return Some(MotivoSemAnalise::SemRoadmapAtivo);
        }
        if !self.tem_chave_de_ia {
            return Some(MotivoSemAnalise::SemChaveDeIa);
        }
        None
    }
}

/// O período conta o dia de hoje.
pub fn inicio_do_periodo(hoje: Date) -> Date {
    hoje.saturating_sub(Duration::days(PERIODO_DA_ANALISE_EM_DIAS - 1))
}

#[cfg(test)]
mod testes {
    use super::*;
    use time::macros::date;

    #[test]
    fn ca_06_9_vale_o_primeiro_motivo_na_ordem_da_spec() {
        use MotivoSemAnalise::{NotasInsuficientes, SemChaveDeIa, SemRoadmapAtivo};

        for (notas_no_periodo, tem_fase_atual, tem_chave_de_ia, motivo) in [
            (2, false, false, Some(NotasInsuficientes)),
            (3, false, false, Some(SemRoadmapAtivo)),
            (3, true, false, Some(SemChaveDeIa)),
            (3, true, true, None),
        ] {
            let condicoes = CondicoesDaAnalise {
                notas_no_periodo,
                tem_fase_atual,
                tem_chave_de_ia,
            };
            assert_eq!(condicoes.motivo_para_nao_analisar(), motivo);
        }
    }

    #[test]
    fn o_periodo_tem_14_dias_contando_hoje() {
        assert_eq!(inicio_do_periodo(date!(2026 - 12 - 23)), date!(2026 - 12 - 10));
    }
}
