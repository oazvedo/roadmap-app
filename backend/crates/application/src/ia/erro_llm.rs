/// Falhas do teste de chave, já normalizadas pelos adapters (RNF-14, ADR-0010).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ErroLlm {
    #[error("Chave inválida ou sem permissão")]
    ChaveInvalida,
    #[error("Limite de requisições atingido. Tente novamente em instantes")]
    LimiteRequisicoes,
    #[error("Cota ou créditos esgotados no provedor")]
    CotaEsgotada,
    #[error("O provedor não respondeu a tempo")]
    Timeout,
    #[error("O provedor de IA está indisponível no momento")]
    ProvedorIndisponivel,
    #[error("A URL base aponta para um endereço não permitido")]
    DestinoNaoPermitido,
    #[error("O provedor de IA recusou o pedido")]
    PedidoRecusado,
}

impl ErroLlm {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::ChaveInvalida => "invalid_key",
            Self::LimiteRequisicoes => "rate_limited",
            Self::CotaEsgotada => "quota_exceeded",
            Self::Timeout => "timeout",
            Self::ProvedorIndisponivel => "provider_unavailable",
            Self::DestinoNaoPermitido => "invalid_base_url",
            Self::PedidoRecusado => "request_refused",
        }
    }

    /// Mensagens do RNF-14 para quando a chave já salva falha em uso.
    pub fn mensagem_em_uso(self) -> &'static str {
        match self {
            Self::ChaveInvalida => "Sua chave de IA foi recusada. Atualize a chave nas configurações.",
            Self::LimiteRequisicoes => {
                "Limite de requisições do provedor atingido. Tente novamente em instantes."
            }
            Self::CotaEsgotada => "Sua cota ou créditos no provedor acabaram.",
            Self::Timeout => "O provedor demorou demais para responder.",
            Self::ProvedorIndisponivel => "O provedor de IA está indisponível no momento.",
            Self::DestinoNaoPermitido => "A URL base aponta para um endereço não permitido",
            Self::PedidoRecusado => {
                "O provedor de IA recusou este pedido. Mude o texto e tente de novo. Se continuar, confira as permissões da sua chave no provedor."
            }
        }
    }

    /// Chave recusada e destino proibido nunca são salvos; falha temporária pode ser salva se a pessoa confirmar.
    pub fn permite_salvar_mesmo_assim(self) -> bool {
        !matches!(self, Self::ChaveInvalida | Self::DestinoNaoPermitido)
    }
}
