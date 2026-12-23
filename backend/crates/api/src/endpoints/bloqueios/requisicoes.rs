use serde::Deserialize;

#[derive(Deserialize)]
pub struct FiltroBloqueios {
    pub status: Option<String>,
}
