use uuid::Uuid;

/// O `Idempotency-Key` que o frontend cria a cada envio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChaveIdempotencia(Uuid);

impl ChaveIdempotencia {
    pub fn para_uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for ChaveIdempotencia {
    fn from(chave: Uuid) -> Self {
        Self(chave)
    }
}
