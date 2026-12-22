use std::sync::Arc;

use domain::compartilhado::UsuarioId;

use crate::compartilhado::ErroAplicacao;
use crate::ia::portas::RepositorioConfigsLlm;

pub struct RemoverConfigLlm {
    repositorio: Arc<dyn RepositorioConfigsLlm>,
}

impl RemoverConfigLlm {
    pub fn new(repositorio: Arc<dyn RepositorioConfigsLlm>) -> Self {
        Self { repositorio }
    }

    /// Idempotente: remover quem não tem configuração também dá certo.
    pub async fn executar(&self, usuario_id: UsuarioId) -> Result<(), ErroAplicacao> {
        self.repositorio.apagar(usuario_id).await?;
        Ok(())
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
    async fn ca_02_6_remocao_apaga_o_material_cifrado() {
        let banco = Arc::new(BancoIa::default());
        let usuario_id = UsuarioId::new();
        salvar(&banco, usuario_id).await;

        RemoverConfigLlm::new(banco.clone())
            .executar(usuario_id)
            .await
            .unwrap();

        assert_eq!(banco.quantidade_de_configs(), 0);
    }

    #[tokio::test]
    async fn remover_sem_configuracao_nao_da_erro() {
        let banco = Arc::new(BancoIa::default());

        let resultado = RemoverConfigLlm::new(banco).executar(UsuarioId::new()).await;

        assert!(resultado.is_ok());
    }

    #[tokio::test]
    async fn ca_rf02_5_nao_remove_a_configuracao_de_outra_pessoa() {
        let banco = Arc::new(BancoIa::default());
        salvar(&banco, UsuarioId::new()).await;

        RemoverConfigLlm::new(banco.clone())
            .executar(UsuarioId::new())
            .await
            .unwrap();

        assert_eq!(banco.quantidade_de_configs(), 1);
    }
}
