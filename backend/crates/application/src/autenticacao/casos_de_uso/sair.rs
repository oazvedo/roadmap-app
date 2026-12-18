use std::sync::Arc;

use domain::sessoes::TokenSessao;

use crate::autenticacao::portas::{GeradorTokenSessao, RepositorioSessoes};
use crate::compartilhado::{ErroAplicacao, Relogio};

pub struct Sair {
    repositorio_sessoes: Arc<dyn RepositorioSessoes>,
    gerador_token: Arc<dyn GeradorTokenSessao>,
    relogio: Arc<dyn Relogio>,
}

impl Sair {
    pub fn new(
        repositorio_sessoes: Arc<dyn RepositorioSessoes>,
        gerador_token: Arc<dyn GeradorTokenSessao>,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            repositorio_sessoes,
            gerador_token,
            relogio,
        }
    }

    pub async fn executar(&self, token: TokenSessao) -> Result<(), ErroAplicacao> {
        let hash = self.gerador_token.calcular_hash(&token);
        let Some(sessao) = self.repositorio_sessoes.buscar_por_hash(hash).await? else {
            return Err(ErroAplicacao::NaoAutenticado);
        };
        if !sessao.esta_valida(self.relogio.agora()) {
            return Err(ErroAplicacao::NaoAutenticado);
        }

        self.repositorio_sessoes
            .apagar(sessao.id(), sessao.usuario_id())
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::autenticacao::casos_de_uso::{Cadastrar, EntradaCadastrar};
    use crate::autenticacao::fakes::{Banco, abridor};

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
    async fn ca_01_6_sair_apaga_a_sessao() {
        let (banco, token) = preparar().await;
        let sair = Sair::new(banco.clone(), banco.clone(), banco.clone());

        sair.executar(TokenSessao::new(token.clone())).await.unwrap();

        assert!(banco.sessoes.lock().unwrap().is_empty());
        let de_novo = sair.executar(TokenSessao::new(token)).await;
        assert_eq!(de_novo.unwrap_err(), ErroAplicacao::NaoAutenticado);
    }
}
