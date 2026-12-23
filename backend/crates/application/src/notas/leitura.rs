use time::{Date, OffsetDateTime};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct DetalhesNota {
    pub id: Uuid,
    pub conteudo: String,
    pub data: Date,
    pub criada_em: OffsetDateTime,
    pub atualizada_em: OffsetDateTime,
    pub tarefas: Vec<TarefaDaNota>,
}

#[derive(Debug, Clone)]
pub struct TarefaDaNota {
    pub id: Uuid,
    pub titulo: String,
}
