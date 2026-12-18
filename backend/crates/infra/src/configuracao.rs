use std::env;

const HORAS_PADRAO_SESSAO: u16 = 24;
const DIAS_PADRAO_SESSAO: u16 = 30;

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
    pub horas_validade_sessao: u16,
    pub dias_limite_sessao: u16,
}

/// Função que busca o valor de uma variável. Nos testes, é trocada por uma com valores fixos.
type LeitorVariavel = fn(&str) -> Option<String>;

impl Configuracao {
    pub fn carregar() -> Result<Self, ErroConfiguracao> {
        Self::carregar_com(ler_do_ambiente)
    }

    fn carregar_com(leitor: LeitorVariavel) -> Result<Self, ErroConfiguracao> {
        let url_banco = ler_variavel(leitor, "DATABASE_URL")?;
        let porta_api = ler_porta(leitor, "API_PORT")?;
        let origem_cors_permitida = ler_variavel(leitor, "CORS_ALLOWED_ORIGIN")?;

        let horas_validade_sessao = ler_prazo(leitor, "SESSION_TTL_HOURS", HORAS_PADRAO_SESSAO)?;
        let dias_limite_sessao = ler_prazo(leitor, "SESSION_MAX_DAYS", DIAS_PADRAO_SESSAO)?;

        Ok(Self {
            url_banco,
            porta_api,
            origem_cors_permitida,
            horas_validade_sessao,
            dias_limite_sessao,
        })
    }
}

fn ler_do_ambiente(nome: &str) -> Option<String> {
    env::var(nome).ok()
}

fn ler_variavel(leitor: LeitorVariavel, nome: &'static str) -> Result<String, ErroConfiguracao> {
    match leitor(nome) {
        Some(valor) => Ok(valor),
        None => Err(ErroConfiguracao::VariavelAusente(nome)),
    }
}

fn ler_prazo(leitor: LeitorVariavel, nome: &'static str, padrao: u16) -> Result<u16, ErroConfiguracao> {
    let Some(texto) = leitor(nome) else {
        return Ok(padrao);
    };
    match texto.parse::<u16>() {
        Ok(prazo) if prazo > 0 => Ok(prazo),
        _ => Err(ErroConfiguracao::ValorInvalido(nome)),
    }
}

fn ler_porta(leitor: LeitorVariavel, nome: &'static str) -> Result<u16, ErroConfiguracao> {
    let texto = ler_variavel(leitor, nome)?;
    match texto.parse::<u16>() {
        Ok(porta) => Ok(porta),
        Err(_) => Err(ErroConfiguracao::ValorInvalido(nome)),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn variaveis_validas(nome: &str) -> Option<String> {
        match nome {
            "DATABASE_URL" => Some("postgres://localhost/teste".to_string()),
            "API_PORT" => Some("8080".to_string()),
            "CORS_ALLOWED_ORIGIN" => Some("http://localhost:5173".to_string()),
            _ => None,
        }
    }

    fn sem_url_do_banco(nome: &str) -> Option<String> {
        match nome {
            "DATABASE_URL" => None,
            _ => variaveis_validas(nome),
        }
    }

    fn com_porta_invalida(nome: &str) -> Option<String> {
        match nome {
            "API_PORT" => Some("70000".to_string()),
            _ => variaveis_validas(nome),
        }
    }

    #[test]
    fn carrega_a_configuracao_com_variaveis_validas() {
        let configuracao = Configuracao::carregar_com(variaveis_validas).unwrap();

        assert_eq!(configuracao.url_banco, "postgres://localhost/teste");
        assert_eq!(configuracao.porta_api, 8080);
        assert_eq!(configuracao.origem_cors_permitida, "http://localhost:5173");
    }

    fn com_validade_zero(nome: &str) -> Option<String> {
        match nome {
            "SESSION_TTL_HOURS" => Some("0".to_string()),
            _ => variaveis_validas(nome),
        }
    }

    #[test]
    fn usa_os_prazos_de_sessao_padrao() {
        let configuracao = Configuracao::carregar_com(variaveis_validas).unwrap();

        assert_eq!(configuracao.horas_validade_sessao, 24);
        assert_eq!(configuracao.dias_limite_sessao, 30);
    }

    #[test]
    fn recusa_prazo_de_sessao_zerado() {
        let erro = Configuracao::carregar_com(com_validade_zero).unwrap_err();

        assert!(matches!(
            erro,
            ErroConfiguracao::ValorInvalido("SESSION_TTL_HOURS")
        ));
    }

    #[test]
    fn informa_qual_variavel_esta_ausente() {
        let erro = Configuracao::carregar_com(sem_url_do_banco).unwrap_err();

        assert!(matches!(erro, ErroConfiguracao::VariavelAusente("DATABASE_URL")));
    }

    #[test]
    fn recusa_porta_fora_do_intervalo() {
        let erro = Configuracao::carregar_com(com_porta_invalida).unwrap_err();

        assert!(matches!(erro, ErroConfiguracao::ValorInvalido("API_PORT")));
    }
}
