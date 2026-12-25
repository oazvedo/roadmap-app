use domain::bloqueios::MotivoSemAnalise;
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
    pub sugestoes: Vec<Sugestao>,
    pub detectado_em: OffsetDateTime,
    pub resolvido_em: Option<OffsetDateTime>,
}

#[derive(Debug, Clone)]
pub struct Sugestao {
    pub texto: String,
    /// A tarefa criada a partir dela, se houver.
    pub tarefa_id: Option<Uuid>,
    pub removivel: bool,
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

#[derive(Debug, Clone, Copy)]
pub struct ContagensDoResumo {
    pub abertos: u64,
    pub resolvidos: u64,
    pub notas_no_periodo: u64,
    /// `None` quando não há roadmap ativo com uma fase atual aceita.
    pub tarefas_da_fase_atual: Option<u64>,
}

#[derive(Debug, Clone, Copy)]
pub struct ResumoDosBloqueios {
    pub contagens: ContagensDoResumo,
    pub motivo_para_nao_analisar: Option<MotivoSemAnalise>,
}
