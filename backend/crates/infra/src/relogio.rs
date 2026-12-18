use application::compartilhado::Relogio;
use time::OffsetDateTime;

pub struct RelogioSistema;

impl Relogio for RelogioSistema {
    fn agora(&self) -> OffsetDateTime {
        OffsetDateTime::now_utc()
    }
}
