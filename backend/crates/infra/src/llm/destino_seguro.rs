use std::net::{IpAddr, SocketAddr};

use application::ia::ErroLlm;
use reqwest::Url;
use tokio::net::lookup_host;

use super::ip_publico::ip_publico;

const PORTA_HTTPS: u16 = 443;

/// URL já conferida, com os endereços aprovados para a conexão (ADR-0010).
pub struct DestinoSeguro {
    pub url: Url,
    pub host: String,
    pub enderecos: Vec<SocketAddr>,
}

/// Recusa tudo que não for `https` sem credenciais apontando só para endereços públicos. Os endereços
/// devolvidos são os que a conexão deve usar, para o DNS não trocar de resposta depois da conferência.
pub async fn validar_destino(texto: &str) -> Result<DestinoSeguro, ErroLlm> {
    let url = Url::parse(texto).map_err(|_| ErroLlm::DestinoNaoPermitido)?;
    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
        return Err(ErroLlm::DestinoNaoPermitido);
    }
    let host = url.host_str().ok_or(ErroLlm::DestinoNaoPermitido)?.to_string();
    let porta = url.port().unwrap_or(PORTA_HTTPS);

    let enderecos = resolver(&host, porta).await?;
    if enderecos.is_empty() || enderecos.iter().any(|endereco| !ip_publico(endereco.ip())) {
        return Err(ErroLlm::DestinoNaoPermitido);
    }
    Ok(DestinoSeguro { url, host, enderecos })
}

async fn resolver(host: &str, porta: u16) -> Result<Vec<SocketAddr>, ErroLlm> {
    let sem_colchetes = host.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = sem_colchetes.parse::<IpAddr>() {
        return Ok(vec![SocketAddr::new(ip, porta)]);
    }
    match lookup_host((host, porta)).await {
        Ok(enderecos) => Ok(enderecos.collect()),
        Err(_) => Err(ErroLlm::ProvedorIndisponivel),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    async fn recusado(url: &str) -> bool {
        matches!(validar_destino(url).await, Err(ErroLlm::DestinoNaoPermitido))
    }

    #[tokio::test]
    async fn ca_rf02_4_recusa_o_que_nao_e_https_ou_tem_credenciais() {
        for url in [
            "http://gateway.exemplo.com/v1",
            "ftp://gateway.exemplo.com",
            "https://usuario:senha@gateway.exemplo.com",
            "https://usuario@gateway.exemplo.com",
            "nao-e-url",
            "file:///etc/passwd",
        ] {
            assert!(recusado(url).await, "{url}");
        }
    }

    #[tokio::test]
    async fn ca_rf02_4_recusa_enderecos_internos_sem_consultar_dns() {
        for url in [
            "https://127.0.0.1/v1",
            "https://10.0.0.5:8443/v1",
            "https://169.254.169.254/latest/meta-data",
            "https://192.168.0.1",
            "https://[::1]/v1",
            "https://[::ffff:10.0.0.1]/v1",
            "https://0.0.0.0",
        ] {
            assert!(recusado(url).await, "{url}");
        }
    }

    #[tokio::test]
    async fn recusa_nome_que_resolve_para_loopback() {
        assert!(recusado("https://localhost/v1").await);
    }

    #[tokio::test]
    async fn aceita_endereco_publico_e_guarda_o_que_foi_aprovado() {
        let destino = validar_destino("https://8.8.8.8:8443/v1").await.unwrap();

        assert_eq!(destino.host, "8.8.8.8");
        assert_eq!(destino.enderecos, vec!["8.8.8.8:8443".parse().unwrap()]);
        assert_eq!(destino.url.path(), "/v1");
    }
}
