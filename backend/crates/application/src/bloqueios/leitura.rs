use domain::bloqueios::MotivoSemAnalise;
use serde_json::{Value, json};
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

/// O que vai para a IA, e a única coisa a que a resposta dela pode se referir (CA-06.1).
#[derive(Debug, Clone, Default)]
pub struct MaterialDaAnalise {
    pub tarefas: Vec<TarefaAnalisada>,
    pub skills: Vec<SkillAnalisada>,
    pub notas: Vec<NotaAnalisada>,
}

#[derive(Debug, Clone)]
pub struct TarefaAnalisada {
    pub id: Uuid,
    pub titulo: String,
    pub status: String,
    /// Só para a tarefa em andamento.
    pub dias_sem_avanco: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct SkillAnalisada {
    pub id: Uuid,
    pub nome: String,
}

#[derive(Debug, Clone)]
pub struct NotaAnalisada {
    pub id: Uuid,
    pub data: Date,
    pub conteudo: String,
    pub tarefas: Vec<Uuid>,
}

/// Quantos bloqueios a análise abriu e quantos abertos ela atualizou.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SaldoDaAnalise {
    pub abertos: u64,
    pub atualizados: u64,
}

impl SaldoDaAnalise {
    /// O que fica guardado na chave de idempotência e é devolvido na repetição.
    pub fn para_resposta(self) -> Value {
        json!({ "opened": self.abertos, "updated": self.atualizados })
    }

    pub fn de_resposta(resposta: &Value) -> Option<Self> {
        Some(Self {
            abertos: resposta["opened"].as_u64()?,
            atualizados: resposta["updated"].as_u64()?,
        })
    }
}
