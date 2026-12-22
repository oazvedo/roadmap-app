use super::ErroIa;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProvedorLlm {
    Anthropic,
    Openai,
    Xai,
    OpenaiCompatible,
}

impl ProvedorLlm {
    pub fn de_texto(texto: &str) -> Result<Self, ErroIa> {
        match texto {
            "anthropic" => Ok(Self::Anthropic),
            "openai" => Ok(Self::Openai),
            "xai" => Ok(Self::Xai),
            "openai_compatible" => Ok(Self::OpenaiCompatible),
            _ => Err(ErroIa::ProvedorDesconhecido),
        }
    }

    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::Openai => "openai",
            Self::Xai => "xai",
            Self::OpenaiCompatible => "openai_compatible",
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn identificadores_fazem_o_caminho_de_ida_e_volta() {
        for texto in ["anthropic", "openai", "xai", "openai_compatible"] {
            assert_eq!(ProvedorLlm::de_texto(texto).unwrap().como_texto(), texto);
        }
    }

    #[test]
    fn recusa_provedor_desconhecido() {
        assert_eq!(
            ProvedorLlm::de_texto("gemini").unwrap_err(),
            ErroIa::ProvedorDesconhecido
        );
    }
}
