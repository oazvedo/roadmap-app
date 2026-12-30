use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize)]
pub struct FiltroBloqueios {
    pub status: Option<String>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct RequisicaoAdicionarSugestao {
    pub suggestion: String,
}
