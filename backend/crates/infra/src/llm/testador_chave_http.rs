use std::time::Duration;

use application::ia::ErroLlm;
use application::ia::portas::TestadorChaveLlm;
use async_trait::async_trait;
use domain::ia::{ChaveApi, ProvedorLlm, UrlBaseLlm};
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderName, HeaderValue};
use reqwest::redirect::Policy;
use reqwest::{Client, Response};

use super::destino_seguro::{DestinoSeguro, validar_destino};
use super::mapeamento_erros::classificar_resposta;

const PRAZO_DO_TESTE: Duration = Duration::from_secs(10);
const LIMITE_DO_CORPO: usize = 4096;
const VERSAO_API_ANTHROPIC: &str = "2023-06-01";

pub struct UrlsProvedores {
    pub anthropic: String,
    pub openai: String,
    pub xai: String,
}

impl Default for UrlsProvedores {
    fn default() -> Self {
        Self {
            anthropic: "https://api.anthropic.com/v1".to_string(),
            openai: "https://api.openai.com/v1".to_string(),
            xai: "https://api.x.ai/v1".to_string(),
        }
    }
}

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
        if let Some(url) = url_base {
            let destino =
                validar_destino(&format!("{}/models", url.como_texto().trim_end_matches('/'))).await?;
            return self
                .pedir(self.cliente_fixado(&destino)?, destino.url.as_str(), cabecalhos)
                .await;
        }
        let url = format!("{}/models", self.url_fixa(provedor));
        self.pedir(self.cliente()?, &url, cabecalhos).await
    }

    fn url_fixa(&self, provedor: ProvedorLlm) -> &str {
        match provedor {
            ProvedorLlm::Anthropic => &self.urls.anthropic,
            ProvedorLlm::Xai => &self.urls.xai,
            ProvedorLlm::Openai | ProvedorLlm::OpenaiCompatible => &self.urls.openai,
        }
    }

    fn cliente(&self) -> Result<Client, ErroLlm> {
        self.construtor()
            .build()
            .map_err(|_| ErroLlm::ProvedorIndisponivel)
    }

    /// Conecta só nos endereços já aprovados, sem refazer a consulta de DNS.
    fn cliente_fixado(&self, destino: &DestinoSeguro) -> Result<Client, ErroLlm> {
        self.construtor()
            .resolve_to_addrs(&destino.host, &destino.enderecos)
            .build()
            .map_err(|_| ErroLlm::ProvedorIndisponivel)
    }

    fn construtor(&self) -> reqwest::ClientBuilder {
        Client::builder().timeout(self.prazo).redirect(Policy::none())
    }

    async fn pedir(&self, cliente: Client, url: &str, cabecalhos: HeaderMap) -> Result<Response, ErroLlm> {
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

fn cabecalhos_de(provedor: ProvedorLlm, chave: &ChaveApi) -> Result<HeaderMap, ErroLlm> {
    let mut cabecalhos = HeaderMap::new();
    if provedor == ProvedorLlm::Anthropic {
        cabecalhos.insert(
            HeaderName::from_static("x-api-key"),
            valor_sensivel(chave.expor())?,
        );
        cabecalhos.insert(
            HeaderName::from_static("anthropic-version"),
            HeaderValue::from_static(VERSAO_API_ANTHROPIC),
        );
    } else {
        cabecalhos.insert(
            AUTHORIZATION,
            valor_sensivel(&format!("Bearer {}", chave.expor()))?,
        );
    }
    Ok(cabecalhos)
}

/// Marcado como sensível para o `reqwest` não deixar o valor aparecer em `Debug` nem em logs.
fn valor_sensivel(texto: &str) -> Result<HeaderValue, ErroLlm> {
    let mut valor = HeaderValue::from_str(texto).map_err(|_| ErroLlm::ChaveInvalida)?;
    valor.set_sensitive(true);
    Ok(valor)
}

fn erro_de_transporte(erro: reqwest::Error) -> ErroLlm {
    if erro.is_timeout() {
        return ErroLlm::Timeout;
    }
    ErroLlm::ProvedorIndisponivel
}

async fn ler_inicio_do_corpo(resposta: Response) -> String {
    let bytes = resposta.bytes().await.unwrap_or_default();
    let inicio = &bytes[..bytes.len().min(LIMITE_DO_CORPO)];
    String::from_utf8_lossy(inicio).into_owned()
}
