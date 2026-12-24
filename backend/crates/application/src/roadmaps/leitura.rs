use time::{Date, OffsetDateTime};
use uuid::Uuid;

/// Modelos de leitura: o que a tela mostra. Os textos de status, tipo e categoria são os do contrato (04).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumoRoadmap {
    pub id: Uuid,
    pub cargo_atual: String,
    pub cargo_alvo: String,
    pub status: String,
    pub total_de_fases: i64,
    pub criado_em: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetalhesRoadmap {
    pub id: Uuid,
    pub cargo_atual: String,
    pub cargo_alvo: String,
    pub anos_experiencia: Option<i16>,
    pub stack: Vec<String>,
    pub horas_por_semana: Option<i16>,
    pub prazo: Option<Date>,
    pub objetivos: Option<String>,
    pub status: String,
    pub criado_em: OffsetDateTime,
    pub fases: Vec<DetalhesFase>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetalhesFase {
    pub id: Uuid,
    pub ordem: i16,
    pub titulo: String,
    pub objetivo: String,
    pub topicos: Vec<String>,
    pub semanas_estimadas: Option<i16>,
    pub status: String,
    pub atualizada_em: OffsetDateTime,
    pub tarefas: Vec<DetalhesTarefa>,
    pub skills: Vec<DetalhesSkill>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetalhesTarefa {
    pub id: Uuid,
    pub titulo: String,
    pub tipo: String,
    pub obrigatoria: bool,
    pub status: String,
    /// `None` para a tarefa que veio com o roadmap.
    pub origem: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetalhesSkill {
    pub id: Uuid,
    pub nome: String,
    pub tipo: String,
    pub categoria: Option<String>,
    pub status: String,
    pub tarefas: Vec<Uuid>,
}
