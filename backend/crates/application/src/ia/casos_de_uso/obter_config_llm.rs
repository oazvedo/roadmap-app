use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::ia::ConfigLlm;

use crate::compartilhado::ErroAplicacao;
use crate::ia::portas::RepositorioConfigsLlm;

pub struct ObterConfigLlm {
    repositorio: Arc<dyn RepositorioConfigsLlm>,
}

impl ObterConfigLlm {
    pub fn new(repositorio: Arc<dyn RepositorioConfigsLlm>) -> Self {
        Self { repositorio }
    }

    pub async fn executar(&self, usuario_id: UsuarioId) -> Result<ConfigLlm, ErroAplicacao> {
        self.repositorio
            .buscar(usuario_id)
            .await?
            .ok_or(ErroAplicacao::ConfigIaNaoEncontrada)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::ia::casos_de_uso::{EntradaSalvarConfigLlm, SalvarConfigLlm};
    use crate::ia::fakes::{BancoIa, CHAVE_VALIDA};

    async fn salvar(banco: &Arc<BancoIa>, usuario_id: UsuarioId) {
        let salvar = SalvarConfigLlm::new(banco.clone(), banco.clone(), banco.clone(), banco.clone());
        let entrada = EntradaSalvarConfigLlm {
            usuario_id,
            provedor: "anthropic".to_string(),
            modelo: None,
            url_base: None,
            chave: CHAVE_VALIDA.to_string(),
            salvar_mesmo_sem_verificar: false,
        };
        salvar.executar(entrada).await.unwrap();
    }

    #[tokio::test]
    async fn devolve_a_configuracao_so_com_a_chave_mascarada() {
        let banco = Arc::new(BancoIa::default());
        let usuario_id = UsuarioId::new();
        salvar(&banco, usuario_id).await;

        let config = ObterConfigLlm::new(banco).executar(usuario_id).await.unwrap();

        assert_eq!(config.chave_mascarada().como_texto(), "sk-ant-••••7f3a");
    }

    #[tokio::test]
    async fn sem_configuracao_devolve_nao_encontrada() {
        let banco = Arc::new(BancoIa::default());

        let resultado = ObterConfigLlm::new(banco).executar(UsuarioId::new()).await;

        assert_eq!(resultado.unwrap_err(), ErroAplicacao::ConfigIaNaoEncontrada);
    }

    #[tokio::test]
    async fn ca_rf02_5_uma_pessoa_nao_ve_a_configuracao_de_outra() {
        let banco = Arc::new(BancoIa::default());
        salvar(&banco, UsuarioId::new()).await;

        let resultado = ObterConfigLlm::new(banco).executar(UsuarioId::new()).await;

        assert_eq!(resultado.unwrap_err(), ErroAplicacao::ConfigIaNaoEncontrada);
    }
}
