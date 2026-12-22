use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct RespostaUsuario {
    pub id: Uuid,
    pub email: String,
}
