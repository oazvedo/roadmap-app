#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusSkill {
    Missing,
    InProgress,
    Mastered,
}

impl StatusSkill {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::InProgress => "in_progress",
            Self::Mastered => "mastered",
        }
    }

    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto {
            "missing" => Some(Self::Missing),
            "in_progress" => Some(Self::InProgress),
            "mastered" => Some(Self::Mastered),
            _ => None,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ca_07_1_textos_do_status_sao_os_do_banco() {
        for (status, texto) in [
            (StatusSkill::Missing, "missing"),
            (StatusSkill::InProgress, "in_progress"),
            (StatusSkill::Mastered, "mastered"),
        ] {
            assert_eq!(status.como_texto(), texto);
            assert_eq!(StatusSkill::de_texto(texto), Some(status));
        }
        assert_eq!(StatusSkill::de_texto("done"), None);
    }
}
