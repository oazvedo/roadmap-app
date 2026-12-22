use std::time::Duration;

use application::ia::ErroLlm;
use application::ia::portas::TestadorChaveLlm;
use async_trait::async_trait;
use domain::ia::{ChaveApi, ProvedorLlm, UrlBaseLlm};
use reqwest::Response;

use super::http::{UrlsProvedores, cabecalhos_de, erro_de_transporte};
use super::mapeamento_erros::classificar_resposta;

const PRAZO_DO_TESTE: Duration = Duration::from_secs(10);
const LIMITE_DO_CORPO: usize = 4096;

/// Testa a chave com `GET /models`, que não gasta tokens (ADR-0010).
pub struct TestadorChaveHttp {
    urls: UrlsProvedores,
    prazo: Duration,
}

impl TestadorChaveHttp {
    pub fn new() -> Self {
        Self::com_urls(UrlsProvedores::default(), PRAZO_DO_TESTE)
    }

    /// Só os testes trocam as URLs fixas; a URL do `openai_compatible` sempre passa por `validar_destino`.
    pub fn com_urls(urls: UrlsProvedores, prazo: Duration) -> Self {
        Self { urls, prazo }
    }

    async fn enviar(
        &self,
        provedor: ProvedorLlm,
        url_base: Option<&UrlBaseLlm>,
        chave: &ChaveApi,
    ) -> Result<Response, ErroLlm> {
        let cabecalhos = cabecalhos_de(provedor, chave)?;
        let (cliente, url) = self
            .urls
            .destino(provedor, url_base, "models", self.prazo)
            .await?;
        cliente
            .get(url)
            .headers(cabecalhos)
            .send()
            .await
            .map_err(erro_de_transporte)
    }
}

impl Default for TestadorChaveHttp {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl TestadorChaveLlm for TestadorChaveHttp {
    async fn testar(
        &self,
        provedor: ProvedorLlm,
        url_base: Option<&UrlBaseLlm>,
        chave: &ChaveApi,
    ) -> Result<(), ErroLlm> {
        let resposta = self.enviar(provedor, url_base, chave).await?;
        let status = resposta.status().as_u16();
        let corpo = ler_inicio_do_corpo(resposta).await;

        match classificar_resposta(status, &corpo) {
            None => Ok(()),
            Some(erro) => Err(erro),
        }
    }
}

async fn ler_inicio_do_corpo(resposta: Response) -> String {
    let bytes = resposta.bytes().await.unwrap_or_default();
    let inicio = &bytes[..bytes.len().min(LIMITE_DO_CORPO)];
    String::from_utf8_lossy(inicio).into_owned()
}
