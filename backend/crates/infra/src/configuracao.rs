use std::env;
use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use zeroize::Zeroize;

const HORAS_PADRAO_SESSAO: u16 = 24;
const DIAS_PADRAO_SESSAO: u16 = 30;
const VERSAO_PADRAO_KEK: i32 = 1;
const TAMANHO_KEK: usize = 32;

#[derive(Debug, thiserror::Error)]
pub enum ErroConfiguracao {
    #[error("variável de ambiente {0} não definida")]
    VariavelAusente(&'static str),
    #[error("variável de ambiente {0} com valor inválido")]
    ValorInvalido(&'static str),
}

/// A KEK (ADR-0003). Sem `Debug` que mostre o valor; zerada ao ser descartada.
#[derive(Clone)]
pub struct ChaveMestra {
    bytes: [u8; TAMANHO_KEK],
    versao: i32,
}

impl ChaveMestra {
    pub fn new(bytes: [u8; TAMANHO_KEK], versao: i32) -> Self {
        Self { bytes, versao }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn versao(&self) -> i32 {
        self.versao
    }
}

impl Drop for ChaveMestra {
    fn drop(&mut self) {
        self.bytes.zeroize();
    }
}

impl fmt::Debug for ChaveMestra {
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str("ChaveMestra(***)")
    }
}

/// Configuração lida das variáveis de ambiente (docs/09 §4).
#[derive(Debug, Clone)]
pub struct Configuracao {
    pub url_banco: String,
    pub porta_api: u16,
    pub origem_cors_permitida: String,
    pub horas_validade_sessao: u16,
    pub dias_limite_sessao: u16,
    pub chave_mestra: ChaveMestra,
    pub documentacao_habilitada: bool,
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

        let chave_mestra = ler_chave_mestra(leitor)?;

        let documentacao_habilitada = ler_opcao(leitor, "API_DOCS_ENABLED")?;

        Ok(Self {
            url_banco,
            porta_api,
            origem_cors_permitida,
            horas_validade_sessao,
            dias_limite_sessao,
            chave_mestra,
            documentacao_habilitada,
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

fn ler_opcao(leitor: LeitorVariavel, nome: &'static str) -> Result<bool, ErroConfiguracao> {
    match leitor(nome).as_deref() {
        None | Some("") | Some("false") => Ok(false),
        Some("true") => Ok(true),
        Some(_) => Err(ErroConfiguracao::ValorInvalido(nome)),
    }
}

fn ler_chave_mestra(leitor: LeitorVariavel) -> Result<ChaveMestra, ErroConfiguracao> {
    let texto = ler_variavel(leitor, "KEK_BASE64")?;
    let bytes = STANDARD
        .decode(texto.trim())
        .ok()
        .and_then(|decodificado| <[u8; TAMANHO_KEK]>::try_from(decodificado).ok())
        .ok_or(ErroConfiguracao::ValorInvalido("KEK_BASE64"))?;

    let versao = match leitor("KEK_VERSION") {
        None => VERSAO_PADRAO_KEK,
        Some(texto) => match texto.parse::<i32>() {
            Ok(versao) if versao > 0 => versao,
            _ => return Err(ErroConfiguracao::ValorInvalido("KEK_VERSION")),
        },
    };
    Ok(ChaveMestra::new(bytes, versao))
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
            "KEK_BASE64" => Some(STANDARD.encode([7_u8; 32])),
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

    fn sem_kek(nome: &str) -> Option<String> {
        match nome {
            "KEK_BASE64" => None,
            _ => variaveis_validas(nome),
        }
    }

    fn com_kek_curta(nome: &str) -> Option<String> {
        match nome {
            "KEK_BASE64" => Some(STANDARD.encode([7_u8; 16])),
            _ => variaveis_validas(nome),
        }
    }

    fn com_kek_que_nao_e_base64(nome: &str) -> Option<String> {
        match nome {
            "KEK_BASE64" => Some("isso não é base64!".to_string()),
            _ => variaveis_validas(nome),
        }
    }

    fn com_versao_da_kek_zero(nome: &str) -> Option<String> {
        match nome {
            "KEK_VERSION" => Some("0".to_string()),
            _ => variaveis_validas(nome),
        }
    }

    #[test]
    fn ca_rf02_1_carrega_a_kek_de_32_bytes_com_versao_padrao() {
        let configuracao = Configuracao::carregar_com(variaveis_validas).unwrap();

        assert_eq!(configuracao.chave_mestra.bytes(), [7_u8; 32]);
        assert_eq!(configuracao.chave_mestra.versao(), 1);
    }

    #[test]
    fn ca_rf02_1_recusa_kek_ausente_vazia_curta_ou_que_nao_e_base64() {
        assert!(matches!(
            Configuracao::carregar_com(sem_kek).unwrap_err(),
            ErroConfiguracao::VariavelAusente("KEK_BASE64")
        ));
        for leitor in [com_kek_curta, com_kek_que_nao_e_base64] {
            assert!(matches!(
                Configuracao::carregar_com(leitor).unwrap_err(),
                ErroConfiguracao::ValorInvalido("KEK_BASE64")
            ));
        }
    }

    #[test]
    fn recusa_versao_da_kek_zerada() {
        let erro = Configuracao::carregar_com(com_versao_da_kek_zero).unwrap_err();

        assert!(matches!(erro, ErroConfiguracao::ValorInvalido("KEK_VERSION")));
    }

    fn com_documentacao(nome: &str) -> Option<String> {
        match nome {
            "API_DOCS_ENABLED" => Some("true".to_string()),
            _ => variaveis_validas(nome),
        }
    }

    #[test]
    fn documentacao_so_liga_quando_pedida() {
        let padrao = Configuracao::carregar_com(variaveis_validas).unwrap();
        let ligada = Configuracao::carregar_com(com_documentacao).unwrap();

        assert!(!padrao.documentacao_habilitada);
        assert!(ligada.documentacao_habilitada);
    }

    #[test]
    fn debug_da_configuracao_nao_mostra_a_kek() {
        let configuracao = Configuracao::carregar_com(variaveis_validas).unwrap();

        assert!(format!("{configuracao:?}").contains("ChaveMestra(***)"));
    }
}
