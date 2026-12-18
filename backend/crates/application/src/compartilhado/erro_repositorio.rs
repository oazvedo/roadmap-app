#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroRepositorio {
    #[error("registro duplicado")]
    Conflito,
    #[error("falha no repositório: {0}")]
    Falha(String),
}
