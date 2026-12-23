use time::{Date, OffsetDateTime};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct DetalhesBloqueio {
    pub id: Uuid,
    pub severidade: String,
    pub status: String,
    pub resumo: String,
    pub origem: OrigemDoBloqueio,
    pub evidencias: Vec<Evidencia>,
    pub sugestoes: Vec<String>,
    pub detectado_em: OffsetDateTime,
    pub resolvido_em: Option<OffsetDateTime>,
}

#[derive(Debug, Clone)]
pub struct OrigemDoBloqueio {
    pub tipo: String,
    pub id: Uuid,
    pub nome: String,
}

#[derive(Debug, Clone)]
pub struct Evidencia {
    pub nota_id: Uuid,
    pub data: Date,
    pub trecho: String,
}
