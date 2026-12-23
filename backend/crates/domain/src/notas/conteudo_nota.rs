use super::ErroNota;

const MAXIMO_CARACTERES: usize = 5000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConteudoNota(String);

impl ConteudoNota {
    pub fn new(texto: &str) -> Result<Self, ErroNota> {
        let texto = texto.trim();
        if texto.is_empty() || texto.chars().count() > MAXIMO_CARACTERES {
            return Err(ErroNota::ConteudoInvalido);
        }
        Ok(Self(texto.to_string()))
    }

    pub fn como_texto(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ca_05_1_aceita_de_1_a_5000_caracteres_sem_os_espacos_das_pontas() {
        for (texto, esperado) in [("a", "a"), ("  estudei \n", "estudei")] {
            assert_eq!(ConteudoNota::new(texto).unwrap().como_texto(), esperado);
        }
        assert!(ConteudoNota::new(&"ç".repeat(5000)).is_ok());
    }

    #[test]
    fn recusa_vazio_so_espacos_e_acima_do_limite() {
        for texto in ["", "  \n\t ", &"a".repeat(5001)] {
            assert_eq!(ConteudoNota::new(texto), Err(ErroNota::ConteudoInvalido));
        }
    }
}
