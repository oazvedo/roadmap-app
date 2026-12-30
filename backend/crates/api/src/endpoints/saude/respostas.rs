use application::saude::casos_de_uso::verificar_saude::SaidaSaude;
use serde::Serialize;
use utoipa::ToSchema;

/// Corpo do `GET /health`. Os nomes dos campos JSON são o contrato da API (ADR-0002).
#[derive(Debug, Serialize, ToSchema)]
pub struct RespostaSaude {
    pub status: &'static str,
    #[serde(rename = "database")]
    pub banco: &'static str,
}

impl RespostaSaude {
    pub fn a_partir_de(saida: &SaidaSaude) -> Self {
        if saida.banco_disponivel {
            return Self {
                status: "ok",
                banco: "ok",
            };
        }

        Self {
            status: "degraded",
            banco: "unavailable",
        }
    }
}
