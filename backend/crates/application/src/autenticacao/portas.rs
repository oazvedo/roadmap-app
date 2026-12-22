use async_trait::async_trait;
use domain::compartilhado::{SessaoId, UsuarioId};
use domain::sessoes::{HashTokenSessao, Sessao, TokenSessao};
use domain::usuarios::{Email, HashSenha, Senha, Usuario};
use time::OffsetDateTime;

use crate::compartilhado::{ErroAplicacao, ErroRepositorio};

#[async_trait]
pub trait RepositorioUsuarios: Send + Sync {
    async fn salvar(&self, usuario: &Usuario) -> Result<(), ErroRepositorio>;
    async fn buscar_por_email(&self, email: &Email) -> Result<Option<Usuario>, ErroRepositorio>;
    async fn buscar_por_id(&self, id: UsuarioId) -> Result<Option<Usuario>, ErroRepositorio>;
}

#[async_trait]
pub trait RepositorioSessoes: Send + Sync {
    async fn salvar(&self, sessao: &Sessao) -> Result<(), ErroRepositorio>;
    async fn buscar_por_hash(&self, hash: HashTokenSessao) -> Result<Option<Sessao>, ErroRepositorio>;
    async fn atualizar_validade(&self, sessao: &Sessao) -> Result<(), ErroRepositorio>;
    async fn apagar(&self, id: SessaoId, usuario_id: UsuarioId) -> Result<(), ErroRepositorio>;
    async fn apagar_vencidas(
        &self,
        usuario_id: UsuarioId,
        agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio>;
}

#[async_trait]
pub trait RepositorioBloqueiosLogin: Send + Sync {
    /// Deve ser atômico: se o e-mail não estiver bloqueado, conta a tentativa e devolve `true`.
    async fn registrar_tentativa(
        &self,
        email: &Email,
        agora: OffsetDateTime,
    ) -> Result<bool, ErroRepositorio>;
    async fn apagar(&self, email: &Email) -> Result<(), ErroRepositorio>;
}

#[async_trait]
pub trait HasherSenha: Send + Sync {
    async fn gerar(&self, senha: &Senha) -> Result<HashSenha, ErroAplicacao>;
    async fn conferir(&self, senha: &Senha, hash: &HashSenha) -> Result<bool, ErroAplicacao>;
    /// Hash sem dono, para o login gastar o mesmo tempo quando o e-mail não existe.
    fn hash_ficticio(&self) -> HashSenha;
}

pub trait GeradorTokenSessao: Send + Sync {
    fn gerar(&self) -> Result<TokenSessao, ErroAplicacao>;
    fn calcular_hash(&self, token: &TokenSessao) -> HashTokenSessao;
}
