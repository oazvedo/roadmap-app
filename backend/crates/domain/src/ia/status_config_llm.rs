#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusConfigLlm {
    Valid,
    Invalid,
    Unverified,
}

impl StatusConfigLlm {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Invalid => "invalid",
            Self::Unverified => "unverified",
        }
    }

    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto {
            "valid" => Some(Self::Valid),
            "invalid" => Some(Self::Invalid),
            "unverified" => Some(Self::Unverified),
            _ => None,
        }
    }
}
