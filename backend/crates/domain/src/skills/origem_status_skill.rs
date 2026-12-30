#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrigemStatusSkill {
    Default,
    Ai,
    User,
    Evidence,
}

impl OrigemStatusSkill {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Ai => "ai",
            Self::User => "user",
            Self::Evidence => "evidence",
        }
    }

    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto {
            "default" => Some(Self::Default),
            "ai" => Some(Self::Ai),
            "user" => Some(Self::User),
            "evidence" => Some(Self::Evidence),
            _ => None,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ca_07_2_textos_da_origem_sao_os_do_banco() {
        for (origem, texto) in [
            (OrigemStatusSkill::Default, "default"),
            (OrigemStatusSkill::Ai, "ai"),
            (OrigemStatusSkill::User, "user"),
            (OrigemStatusSkill::Evidence, "evidence"),
        ] {
            assert_eq!(origem.como_texto(), texto);
            assert_eq!(OrigemStatusSkill::de_texto(texto), Some(origem));
        }
        assert_eq!(OrigemStatusSkill::de_texto("system"), None);
    }
}
