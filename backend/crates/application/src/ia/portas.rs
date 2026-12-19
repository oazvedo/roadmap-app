use async_trait::async_trait;
use domain::compartilhado::UsuarioId;
use domain::ia::{ChaveApi, ChaveCifrada, ConfigLlm, ProvedorLlm, UrlBaseLlm};

use super::ErroLlm;
use crate::compartilhado::{ErroAplicacao, ErroRepositorio};

#[async_trait]
pub trait RepositorioConfigsLlm: Send + Sync {
    /// Substitui a configuração da pessoa, se já houver uma (uma ativa por usuário).
    async fn salvar(&self, config: &ConfigLlm, chave: &ChaveCifrada) -> Result<(), ErroRepositorio>;
    async fn buscar(&self, usuario_id: UsuarioId) -> Result<Option<ConfigLlm>, ErroRepositorio>;
    async fn buscar_com_chave(
        &self,
        usuario_id: UsuarioId,
    ) -> Result<Option<(ConfigLlm, ChaveCifrada)>, ErroRepositorio>;
    async fn apagar(&self, usuario_id: UsuarioId) -> Result<(), ErroRepositorio>;
}

/// O `usuario_id` e o provedor entram como dados autenticados: o material cifrado de uma pessoa não serve para outra.
pub trait CifradorChave: Send + Sync {
    fn cifrar(
        &self,
        chave: &ChaveApi,
        usuario_id: UsuarioId,
        provedor: ProvedorLlm,
    ) -> Result<ChaveCifrada, ErroAplicacao>;
    fn decifrar(
        &self,
        cifrada: &ChaveCifrada,
        usuario_id: UsuarioId,
        provedor: ProvedorLlm,
    ) -> Result<ChaveApi, ErroAplicacao>;
}

#[async_trait]
pub trait TestadorChaveLlm: Send + Sync {
    async fn testar(
        &self,
        provedor: ProvedorLlm,
        url_base: Option<&UrlBaseLlm>,
        chave: &ChaveApi,
    ) -> Result<(), ErroLlm>;
}
