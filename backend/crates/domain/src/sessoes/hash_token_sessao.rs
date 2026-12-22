#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HashTokenSessao([u8; 32]);

impl HashTokenSessao {
    pub fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn como_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}
