use std::fmt;

pub struct TokenSessao(String);

impl TokenSessao {
    pub fn new(texto: String) -> Self {
        Self(texto)
    }

    pub fn expor(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for TokenSessao {
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str("TokenSessao(***)")
    }
}
