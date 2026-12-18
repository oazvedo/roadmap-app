use std::fmt;

use super::ErroUsuario;

const TAMANHO_MINIMO: usize = 10;
const TAMANHO_MAXIMO: usize = 128;

pub struct Senha(String);

impl Senha {
    pub fn new(texto: String) -> Result<Self, ErroUsuario> {
        let tamanho = texto.chars().count();
        if tamanho < TAMANHO_MINIMO {
            return Err(ErroUsuario::SenhaCurta);
        }
        if tamanho > TAMANHO_MAXIMO {
            return Err(ErroUsuario::SenhaLonga);
        }
        Ok(Self(texto))
    }

    pub fn expor(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Senha {
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str("Senha(***)")
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aceita_de_10_a_128_caracteres() {
        assert!(Senha::new("á".repeat(10)).is_ok());
        assert!(Senha::new("á".repeat(128)).is_ok());
        assert_eq!(Senha::new("a".repeat(9)).unwrap_err(), ErroUsuario::SenhaCurta);
        assert_eq!(Senha::new("a".repeat(129)).unwrap_err(), ErroUsuario::SenhaLonga);
    }

    #[test]
    fn ca_01_2_debug_nao_mostra_a_senha() {
        let senha = Senha::new("segredo-muito-longo".to_string()).unwrap();

        assert_eq!(format!("{senha:?}"), "Senha(***)");
    }
}
