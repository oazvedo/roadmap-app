#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ErroNota {
    #[error("Escreva a nota, com até 5.000 caracteres.")]
    ConteudoInvalido,
    #[error("A data da nota não pode ser no futuro.")]
    DataNoFuturo,
}
