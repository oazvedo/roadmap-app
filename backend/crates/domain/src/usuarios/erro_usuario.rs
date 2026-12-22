#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ErroUsuario {
    #[error("E-mail inválido.")]
    EmailInvalido,
    #[error("A senha precisa ter no mínimo 10 caracteres.")]
    SenhaCurta,
    #[error("A senha pode ter no máximo 128 caracteres.")]
    SenhaLonga,
}
