use super::ErroUsuario;

const TAMANHO_MAXIMO: usize = 254;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn new(texto: &str) -> Result<Self, ErroUsuario> {
        let email = texto.trim().to_lowercase();
        if email.chars().count() > TAMANHO_MAXIMO || email.contains(char::is_whitespace) {
            return Err(ErroUsuario::EmailInvalido);
        }

        let Some((nome, dominio)) = email.split_once('@') else {
            return Err(ErroUsuario::EmailInvalido);
        };
        let dominio_valido = dominio.contains('.')
            && !dominio.starts_with('.')
            && !dominio.ends_with('.')
            && !dominio.contains('@');
        if nome.is_empty() || !dominio_valido {
            return Err(ErroUsuario::EmailInvalido);
        }

        Ok(Self(email))
    }

    pub fn como_texto(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ca_01_1_normaliza_espacos_e_maiusculas() {
        let email = Email::new("  Ana@Example.COM ").unwrap();

        assert_eq!(email.como_texto(), "ana@example.com");
    }

    #[test]
    fn rejeita_formatos_invalidos() {
        let longo = format!("{}@example.com", "a".repeat(243));
        for texto in [
            "",
            "ana",
            "@example.com",
            "ana@",
            "ana@local",
            "a b@x.com",
            "a@@x.com",
            &longo,
        ] {
            assert_eq!(Email::new(texto), Err(ErroUsuario::EmailInvalido), "{texto}");
        }
    }
}
