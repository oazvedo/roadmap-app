use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::sessoes::{PoliticaSessao, Sessao, TokenSessao};
use domain::usuarios::{Email, Usuario};
use time::OffsetDateTime;

use crate::autenticacao::portas::{GeradorTokenSessao, RepositorioSessoes};
use crate::compartilhado::{ErroAplicacao, Relogio};

#[derive(Debug)]
pub struct SessaoAberta {
    pub usuario_id: UsuarioId,
    pub email: Email,
    pub token: TokenSessao,
    pub expira_em: OffsetDateTime,
}

pub struct AbrirSessao {
    repositorio_sessoes: Arc<dyn RepositorioSessoes>,
    gerador_token: Arc<dyn GeradorTokenSessao>,
    politica: PoliticaSessao,
    relogio: Arc<dyn Relogio>,
}

impl AbrirSessao {
    pub fn new(
        repositorio_sessoes: Arc<dyn RepositorioSessoes>,
        gerador_token: Arc<dyn GeradorTokenSessao>,
        politica: PoliticaSessao,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            repositorio_sessoes,
            gerador_token,
            politica,
            relogio,
        }
    }

    pub async fn executar(&self, usuario: &Usuario) -> Result<SessaoAberta, ErroAplicacao> {
        let agora = self.relogio.agora();
        let token = self.gerador_token.gerar()?;
        let hash = self.gerador_token.calcular_hash(&token);
        let sessao = Sessao::new(usuario.id(), hash, agora, &self.politica);

        self.repositorio_sessoes
            .apagar_vencidas(usuario.id(), agora)
            .await?;
        self.repositorio_sessoes.salvar(&sessao).await?;

        Ok(SessaoAberta {
            usuario_id: usuario.id(),
            email: usuario.email().clone(),
            token,
            expira_em: sessao.expira_em(),
        })
    }
}
