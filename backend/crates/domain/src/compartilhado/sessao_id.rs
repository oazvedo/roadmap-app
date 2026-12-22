use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessaoId(Uuid);

impl SessaoId {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn para_uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for SessaoId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}
