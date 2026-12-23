use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BloqueioId(Uuid);

impl BloqueioId {
    pub fn para_uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for BloqueioId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}
