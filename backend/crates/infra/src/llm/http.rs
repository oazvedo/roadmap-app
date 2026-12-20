//! O que o teste de chave e a geração têm em comum ao falar com um provedor.

use std::time::Duration;

use application::ia::ErroLlm;
use domain::ia::{ChaveApi, ProvedorLlm, UrlBaseLlm};
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderName, HeaderValue};
use reqwest::redirect::Policy;
use reqwest::{Client, ClientBuilder, Url};

use super::destino_seguro::validar_destino;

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

impl UrlsProvedores {
    /// Cliente e endereço prontos. A URL informada pela pessoa só é usada depois de `validar_destino`.
    pub(super) async fn destino(
        &self,
        provedor: ProvedorLlm,
        url_base: Option<&UrlBaseLlm>,
        caminho: &str,
        prazo: Duration,
    ) -> Result<(Client, Url), ErroLlm> {
        let Some(url_base) = url_base else {
            let url = format!("{}/{caminho}", self.fixa(provedor));
            let url = Url::parse(&url).map_err(|_| ErroLlm::ProvedorIndisponivel)?;
            return Ok((construir(construtor(prazo))?, url));
        };
        let base = url_base.como_texto().trim_end_matches('/');
        let destino = validar_destino(&format!("{base}/{caminho}")).await?;
        // Conecta só nos endereços já aprovados, sem refazer a consulta de DNS.
        let cliente = construtor(prazo).resolve_to_addrs(&destino.host, &destino.enderecos);
        Ok((construir(cliente)?, destino.url))
    }

    fn fixa(&self, provedor: ProvedorLlm) -> &str {
        match provedor {
            ProvedorLlm::Anthropic => &self.anthropic,
            ProvedorLlm::Xai => &self.xai,
            ProvedorLlm::Openai | ProvedorLlm::OpenaiCompatible => &self.openai,
        }
    }
}

fn construtor(prazo: Duration) -> ClientBuilder {
    Client::builder().timeout(prazo).redirect(Policy::none())
}

fn construir(construtor: ClientBuilder) -> Result<Client, ErroLlm> {
    construtor.build().map_err(|_| ErroLlm::ProvedorIndisponivel)
}

pub(super) fn cabecalhos_de(provedor: ProvedorLlm, chave: &ChaveApi) -> Result<HeaderMap, ErroLlm> {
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

pub(super) fn erro_de_transporte(erro: reqwest::Error) -> ErroLlm {
    if erro.is_timeout() {
        return ErroLlm::Timeout;
    }
    ErroLlm::ProvedorIndisponivel
}
