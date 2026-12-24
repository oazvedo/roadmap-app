use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct FiltroBloqueios {
    pub status: Option<String>,
}

#[derive(Deserialize, Serialize)]
pub struct RequisicaoAdicionarSugestao {
    pub suggestion: String,
}
