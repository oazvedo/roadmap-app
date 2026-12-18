use std::fmt;

#[derive(Clone, PartialEq, Eq)]
pub struct HashSenha(String);

impl HashSenha {
    pub fn new(texto: String) -> Self {
        Self(texto)
    }

    pub fn expor(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for HashSenha {
    fn fmt(&self, saida: &mut fmt::Formatter<'_>) -> fmt::Result {
        saida.write_str("HashSenha(***)")
    }
}
