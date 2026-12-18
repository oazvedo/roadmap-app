use domain::sessoes::PoliticaSessao;
use time::Duration;

pub fn politica() -> PoliticaSessao {
    PoliticaSessao::new(Duration::hours(24), Duration::days(30))
}
