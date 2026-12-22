use super::ErroIa;

const PREFIXO_HTTPS: &str = "https://";
const TAMANHO_MAXIMO: usize = 500;

/// Só valida a forma. Para onde a URL aponta é conferido na `infra`, antes de qualquer requisição (ADR-0010).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlBaseLlm(String);

impl UrlBaseLlm {
    pub fn new(texto: &str) -> Result<Self, ErroIa> {
        let texto = texto.trim();
        if texto.chars().count() > TAMANHO_MAXIMO || texto.chars().any(char::is_whitespace) {
            return Err(ErroIa::UrlBaseInvalida);
        }
        let Some(resto) = texto.strip_prefix(PREFIXO_HTTPS) else {
            return Err(ErroIa::UrlBaseInvalida);
        };
        let autoridade = resto.split(['/', '?', '#']).next().unwrap_or_default();
        if autoridade.is_empty() || autoridade.contains('@') {
            return Err(ErroIa::UrlBaseInvalida);
        }
        Ok(Self(texto.to_string()))
    }

    pub fn restaurar(texto: String) -> Self {
        Self(texto)
    }

    pub fn como_texto(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aceita_https_com_caminho() {
        assert!(UrlBaseLlm::new("https://gateway.exemplo.com/v1").is_ok());
        assert!(UrlBaseLlm::new("https://gateway.exemplo.com:8443").is_ok());
    }

    #[test]
    fn ca_rf02_4_recusa_o_que_nao_e_https_ou_tem_credenciais() {
        for url in [
            "http://gateway.exemplo.com/v1",
            "ftp://gateway.exemplo.com",
            "gateway.exemplo.com",
            "https://",
            "https:///v1",
            "https://usuario:senha@gateway.exemplo.com",
            "https://gateway .exemplo.com",
        ] {
            assert_eq!(
                UrlBaseLlm::new(url).unwrap_err(),
                ErroIa::UrlBaseInvalida,
                "{url}"
            );
        }
    }

    #[test]
    fn recusa_url_longa_demais() {
        let url = format!("https://exemplo.com/{}", "a".repeat(500));

        assert_eq!(UrlBaseLlm::new(&url).unwrap_err(), ErroIa::UrlBaseInvalida);
    }
}
