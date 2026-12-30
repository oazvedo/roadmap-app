use application::bloqueios::leitura::{DetalhesBloqueio, Evidencia, ResumoDosBloqueios, SaldoDaAnalise};
use domain::bloqueios::{MotivoSemAnalise, PERIODO_DA_ANALISE_EM_DIAS};
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RespostaBloqueio {
    id: Uuid,
    severity: String,
    status: String,
    summary: String,
    origin: RespostaOrigem,
    evidences: Vec<RespostaEvidencia>,
    suggestions: Vec<RespostaSugestao>,
    #[serde(with = "time::serde::rfc3339")]
    detected_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    resolved_at: Option<OffsetDateTime>,
}

#[derive(Serialize, ToSchema)]
struct RespostaOrigem {
    r#type: String,
    id: Uuid,
    name: String,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct RespostaEvidencia {
    note_id: Uuid,
    note_date: String,
    excerpt: String,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct RespostaSugestao {
    text: String,
    task_id: Option<Uuid>,
    removable: bool,
}

impl From<DetalhesBloqueio> for RespostaBloqueio {
    fn from(bloqueio: DetalhesBloqueio) -> Self {
        let mut evidences = Vec::new();
        for evidencia in bloqueio.evidencias {
            evidences.push(RespostaEvidencia::from(evidencia));
        }
        let mut suggestions = Vec::new();
        for sugestao in bloqueio.sugestoes {
            suggestions.push(RespostaSugestao {
                text: sugestao.texto,
                task_id: sugestao.tarefa_id,
                removable: sugestao.removivel,
            });
        }
        Self {
            id: bloqueio.id,
            severity: bloqueio.severidade,
            status: bloqueio.status,
            summary: bloqueio.resumo,
            origin: RespostaOrigem {
                r#type: bloqueio.origem.tipo,
                id: bloqueio.origem.id,
                name: bloqueio.origem.nome,
            },
            evidences,
            suggestions,
            detected_at: bloqueio.detectado_em,
            resolved_at: bloqueio.resolvido_em,
        }
    }
}

impl From<Evidencia> for RespostaEvidencia {
    fn from(evidencia: Evidencia) -> Self {
        Self {
            note_id: evidencia.nota_id,
            note_date: evidencia.data.to_string(),
            excerpt: evidencia.trecho,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RespostaResumo {
    open_total: u64,
    resolved_total: u64,
    period_days: i64,
    notes_in_period: u64,
    current_phase_tasks: u64,
    unavailable_reason: Option<&'static str>,
}

impl From<ResumoDosBloqueios> for RespostaResumo {
    fn from(resumo: ResumoDosBloqueios) -> Self {
        Self {
            open_total: resumo.contagens.abertos,
            resolved_total: resumo.contagens.resolvidos,
            period_days: PERIODO_DA_ANALISE_EM_DIAS,
            notes_in_period: resumo.contagens.notas_no_periodo,
            current_phase_tasks: resumo.contagens.tarefas_da_fase_atual.unwrap_or(0),
            unavailable_reason: resumo.motivo_para_nao_analisar.map(MotivoSemAnalise::codigo),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct RespostaAnalise {
    opened: u64,
    updated: u64,
}

impl From<SaldoDaAnalise> for RespostaAnalise {
    fn from(saldo: SaldoDaAnalise) -> Self {
        Self {
            opened: saldo.abertos,
            updated: saldo.atualizados,
        }
    }
}
