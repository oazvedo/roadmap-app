use application::bloqueios::leitura::{DetalhesBloqueio, Evidencia};
use serde::Serialize;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Serialize)]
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

#[derive(Serialize)]
struct RespostaOrigem {
    r#type: String,
    id: Uuid,
    name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RespostaEvidencia {
    note_id: Uuid,
    note_date: String,
    excerpt: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RespostaSugestao {
    text: String,
    /// Sempre `null` até a sugestão poder virar tarefa.
    task_id: Option<Uuid>,
}

impl From<DetalhesBloqueio> for RespostaBloqueio {
    fn from(bloqueio: DetalhesBloqueio) -> Self {
        let mut evidences = Vec::new();
        for evidencia in bloqueio.evidencias {
            evidences.push(RespostaEvidencia::from(evidencia));
        }
        let mut suggestions = Vec::new();
        for text in bloqueio.sugestoes {
            suggestions.push(RespostaSugestao { text, task_id: None });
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
