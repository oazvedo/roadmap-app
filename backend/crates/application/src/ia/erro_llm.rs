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
}

impl ErroLlm {
    /// Chave recusada e destino proibido nunca são salvos; falha temporária pode ser salva se a pessoa confirmar.
    pub fn permite_salvar_mesmo_assim(self) -> bool {
        !matches!(self, Self::ChaveInvalida | Self::DestinoNaoPermitido)
    }
}
