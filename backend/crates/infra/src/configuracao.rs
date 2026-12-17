use std::env;

#[derive(Debug, thiserror::Error)]
pub enum ErroConfiguracao {
    #[error("variável de ambiente {0} não definida")]
    VariavelAusente(&'static str),
    #[error("variável de ambiente {0} com valor inválido")]
    ValorInvalido(&'static str),
}

/// Configuração lida das variáveis de ambiente (docs/09 §4).
#[derive(Debug, Clone)]
pub struct Configuracao {
    pub url_banco: String,
    pub porta_api: u16,
    pub origem_cors_permitida: String,
}

impl Configuracao {
    pub fn carregar() -> Result<Self, ErroConfiguracao> {
        let url_banco = ler_variavel("DATABASE_URL")?;
        let porta_api = ler_porta("API_PORT")?;
        let origem_cors_permitida = ler_variavel("CORS_ALLOWED_ORIGIN")?;

        Ok(Self {
            url_banco,
            porta_api,
            origem_cors_permitida,
        })
    }
}

fn ler_variavel(nome: &'static str) -> Result<String, ErroConfiguracao> {
    match env::var(nome) {
        Ok(valor) => Ok(valor),
        Err(_) => Err(ErroConfiguracao::VariavelAusente(nome)),
    }
}

fn ler_porta(nome: &'static str) -> Result<u16, ErroConfiguracao> {
    let texto = ler_variavel(nome)?;
    match texto.parse::<u16>() {
        Ok(porta) => Ok(porta),
        Err(_) => Err(ErroConfiguracao::ValorInvalido(nome)),
    }
}
