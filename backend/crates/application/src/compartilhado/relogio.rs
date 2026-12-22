use time::OffsetDateTime;

pub trait Relogio: Send + Sync {
    fn agora(&self) -> OffsetDateTime;
}
