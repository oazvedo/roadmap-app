use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::ia::{ChaveApi, ProvedorLlm, UrlBaseLlm};

use crate::compartilhado::ErroAplicacao;
use crate::ia::portas::{CifradorChave, RepositorioConfigsLlm};

#[derive(Debug)]
pub struct ChaveParaUso {
    pub provedor: ProvedorLlm,
    pub modelo: Option<String>,
    pub url_base: Option<UrlBaseLlm>,
    pub chave: ChaveApi,
}

/// Único caminho que devolve a chave em texto puro, só em memória e para uma chamada ao provedor.
pub struct ObterChaveParaUso {
    repositorio: Arc<dyn RepositorioConfigsLlm>,
    cifrador: Arc<dyn CifradorChave>,
}

impl ObterChaveParaUso {
    pub fn new(repositorio: Arc<dyn RepositorioConfigsLlm>, cifrador: Arc<dyn CifradorChave>) -> Self {
        Self {
            repositorio,
            cifrador,
        }
    }

    pub async fn executar(&self, usuario_id: UsuarioId) -> Result<ChaveParaUso, ErroAplicacao> {
        let Some((config, cifrada)) = self.repositorio.buscar_com_chave(usuario_id).await? else {
            return Err(ErroAplicacao::IaNaoConfigurada);
        };
        let chave = self.cifrador.decifrar(&cifrada, usuario_id, config.provedor())?;

        Ok(ChaveParaUso {
            provedor: config.provedor(),
            modelo: config.modelo().map(str::to_string),
            url_base: config.url_base().cloned(),
            chave,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::ia::casos_de_uso::{EntradaSalvarConfigLlm, SalvarConfigLlm};
    use crate::ia::fakes::{BancoIa, CHAVE_VALIDA};

    #[tokio::test]
    async fn devolve_a_chave_original_depois_de_salva() {
        let banco = Arc::new(BancoIa::default());
        let usuario_id = UsuarioId::new();
        let salvar = SalvarConfigLlm::new(banco.clone(), banco.clone(), banco.clone(), banco.clone());
        let entrada = EntradaSalvarConfigLlm {
            usuario_id,
            provedor: "anthropic".to_string(),
            modelo: Some("claude-sonnet".to_string()),
            url_base: None,
            chave: CHAVE_VALIDA.to_string(),
            salvar_mesmo_sem_verificar: false,
        };
        salvar.executar(entrada).await.unwrap();

        let uso = ObterChaveParaUso::new(banco.clone(), banco)
            .executar(usuario_id)
            .await
            .unwrap();

        assert_eq!(uso.chave.expor(), CHAVE_VALIDA);
        assert_eq!(uso.modelo.as_deref(), Some("claude-sonnet"));
    }

    #[tokio::test]
    async fn sem_chave_configurada_pede_para_configurar() {
        let banco = Arc::new(BancoIa::default());

        let resultado = ObterChaveParaUso::new(banco.clone(), banco)
            .executar(UsuarioId::new())
            .await;

        assert_eq!(resultado.unwrap_err(), ErroAplicacao::IaNaoConfigurada);
    }
}
