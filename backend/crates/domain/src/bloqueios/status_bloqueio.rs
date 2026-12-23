#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusBloqueio {
    Open,
    Resolved,
}

impl StatusBloqueio {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Resolved => "resolved",
        }
    }

    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto {
            "open" => Some(Self::Open),
            "resolved" => Some(Self::Resolved),
            _ => None,
        }
    }
}
