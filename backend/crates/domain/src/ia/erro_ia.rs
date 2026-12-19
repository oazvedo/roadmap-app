#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ErroIa {
    #[error("Escolha um provedor de IA válido.")]
    ProvedorDesconhecido,
    #[error("Informe a chave de API completa.")]
    ChaveCurta,
    #[error("A chave de API é longa demais.")]
    ChaveLonga,
    #[error("Informe uma URL https válida, sem usuário e senha.")]
    UrlBaseInvalida,
    #[error("Informe a URL base do provedor.")]
    UrlBaseObrigatoria,
    #[error("A URL base só vale para provedores compatíveis com OpenAI.")]
    UrlBaseNaoPermitida,
    #[error("O nome do modelo pode ter no máximo 100 caracteres.")]
    ModeloLongo,
}
