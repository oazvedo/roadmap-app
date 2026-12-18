use domain::usuarios::ErroUsuario;

use super::ErroRepositorio;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroAplicacao {
    #[error(transparent)]
    Validacao(#[from] ErroUsuario),
    #[error("É preciso aceitar a Política de Privacidade.")]
    AceitePrivacidadeObrigatorio,
    #[error("Este e-mail já está em uso")]
    EmailEmUso,
    #[error("E-mail ou senha incorretos.")]
    CredenciaisInvalidas,
    #[error("Muitas tentativas sem sucesso. Por segurança, o login está bloqueado por 15 minutos.")]
    LoginBloqueado,
    #[error("Faça login para continuar.")]
    NaoAutenticado,
    #[error("Erro inesperado: {0}")]
    Inesperado(String),
}

impl From<ErroRepositorio> for ErroAplicacao {
    fn from(erro: ErroRepositorio) -> Self {
        Self::Inesperado(erro.to_string())
    }
}
