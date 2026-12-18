use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::sessoes::{PoliticaSessao, TokenSessao};
use domain::usuarios::Email;
use time::OffsetDateTime;

use crate::autenticacao::portas::{GeradorTokenSessao, RepositorioSessoes, RepositorioUsuarios};
use crate::compartilhado::{ErroAplicacao, Relogio};

#[derive(Debug)]
pub struct UsuarioAutenticado {
    pub usuario_id: UsuarioId,
    pub email: Email,
    /// Preenchido quando a sessão foi renovada e o cookie precisa ser reenviado.
    pub renovada_ate: Option<OffsetDateTime>,
}

pub struct BuscarUsuarioDaSessao {
    repositorio_sessoes: Arc<dyn RepositorioSessoes>,
    repositorio_usuarios: Arc<dyn RepositorioUsuarios>,
    gerador_token: Arc<dyn GeradorTokenSessao>,
    politica: PoliticaSessao,
    relogio: Arc<dyn Relogio>,
}

impl BuscarUsuarioDaSessao {
    pub fn new(
        repositorio_sessoes: Arc<dyn RepositorioSessoes>,
        repositorio_usuarios: Arc<dyn RepositorioUsuarios>,
        gerador_token: Arc<dyn GeradorTokenSessao>,
        politica: PoliticaSessao,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            repositorio_sessoes,
            repositorio_usuarios,
            gerador_token,
            politica,
            relogio,
        }
    }

    pub async fn executar(&self, token: TokenSessao) -> Result<UsuarioAutenticado, ErroAplicacao> {
        let agora = self.relogio.agora();
        let hash = self.gerador_token.calcular_hash(&token);
        let Some(mut sessao) = self.repositorio_sessoes.buscar_por_hash(hash).await? else {
            return Err(ErroAplicacao::NaoAutenticado);
        };
        if !sessao.esta_valida(agora) {
            return Err(ErroAplicacao::NaoAutenticado);
        }
        let usuario_id = sessao.usuario_id();
        let Some(usuario) = self.repositorio_usuarios.buscar_por_id(usuario_id).await? else {
            return Err(ErroAplicacao::NaoAutenticado);
        };

        let mut renovada_ate = None;
        if sessao.precisa_renovar(agora, &self.politica) {
            sessao.renovar(agora, &self.politica);
            self.repositorio_sessoes.atualizar_validade(&sessao).await?;
            renovada_ate = Some(sessao.expira_em());
        }

        Ok(UsuarioAutenticado {
            usuario_id,
            email: usuario.email().clone(),
            renovada_ate,
        })
    }
}

#[cfg(test)]
mod testes {
    use time::Duration;

    use super::*;
    use crate::autenticacao::casos_de_uso::{Cadastrar, EntradaCadastrar};
    use crate::autenticacao::fakes::{Banco, abridor, politica};

    fn caso(banco: &Arc<Banco>) -> BuscarUsuarioDaSessao {
        BuscarUsuarioDaSessao::new(
            banco.clone(),
            banco.clone(),
            banco.clone(),
            politica(),
            banco.clone(),
        )
    }

    async fn preparar() -> (Arc<Banco>, String) {
        let banco = Arc::new(Banco::default());
        let cadastrar = Cadastrar::new(banco.clone(), banco.clone(), abridor(&banco), banco.clone());
        let entrada = EntradaCadastrar {
            email: "ana@example.com".to_string(),
            senha: "senha-bem-longa".to_string(),
            aceitou_privacidade: true,
        };
        let aberta = cadastrar.executar(entrada).await.unwrap();
        (banco, aberta.token.expor().to_string())
    }

    #[tokio::test]
    async fn ca_rf01_11_renova_depois_de_1_hora() {
        let (banco, token) = preparar().await;
        let buscar = caso(&banco);

        let logo = buscar.executar(TokenSessao::new(token.clone())).await.unwrap();
        assert_eq!(logo.renovada_ate, None);

        banco.avancar(Duration::hours(2));
        let depois = buscar.executar(TokenSessao::new(token)).await.unwrap();
        assert_eq!(depois.renovada_ate, Some(banco.agora() + Duration::hours(24)));
    }

    #[tokio::test]
    async fn ca_01_3_sessao_vencida_ou_inexistente_nao_autentica() {
        let (banco, token) = preparar().await;
        let buscar = caso(&banco);

        let inexistente = buscar.executar(TokenSessao::new("outro".to_string())).await;
        assert_eq!(inexistente.unwrap_err(), ErroAplicacao::NaoAutenticado);

        banco.avancar(Duration::hours(24));
        let vencida = buscar.executar(TokenSessao::new(token)).await;
        assert_eq!(vencida.unwrap_err(), ErroAplicacao::NaoAutenticado);
    }
}
