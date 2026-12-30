use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema)]
pub struct RespostaUsuario {
    pub id: Uuid,
    pub email: String,
}
