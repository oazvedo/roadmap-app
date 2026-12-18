use application::autenticacao::portas::GeradorTokenSessao;
use application::compartilhado::ErroAplicacao;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use domain::sessoes::{HashTokenSessao, TokenSessao};
use sha2::{Digest, Sha256};

const TAMANHO_TOKEN: usize = 32;

pub struct GeradorTokenSessaoSistema;

impl GeradorTokenSessao for GeradorTokenSessaoSistema {
    fn gerar(&self) -> Result<TokenSessao, ErroAplicacao> {
        let mut bytes = [0; TAMANHO_TOKEN];
        if let Err(erro) = getrandom::fill(&mut bytes) {
            return Err(ErroAplicacao::Inesperado(erro.to_string()));
        }
        Ok(TokenSessao::new(URL_SAFE_NO_PAD.encode(bytes)))
    }

    fn calcular_hash(&self, token: &TokenSessao) -> HashTokenSessao {
        HashTokenSessao::new(Sha256::digest(token.expor()).into())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn gera_32_bytes_diferentes_em_base64url() {
        let primeiro = GeradorTokenSessaoSistema.gerar().unwrap();
        let segundo = GeradorTokenSessaoSistema.gerar().unwrap();

        assert_eq!(URL_SAFE_NO_PAD.decode(primeiro.expor()).unwrap().len(), 32);
        assert_ne!(primeiro.expor(), segundo.expor());
    }

    #[test]
    fn calcula_o_sha_256_do_token() {
        let hash = GeradorTokenSessaoSistema.calcular_hash(&TokenSessao::new("abc".to_string()));

        assert_eq!(hash.como_bytes()[..4], [0xba, 0x78, 0x16, 0xbf]);
    }
}
