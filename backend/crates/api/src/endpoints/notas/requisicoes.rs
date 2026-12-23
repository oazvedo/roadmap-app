use application::notas::casos_de_uso::EntradaCriarNota;
use domain::roadmaps::TarefaId;
use serde::{Deserialize, Serialize};
use time::Date;
use time::format_description::well_known::Iso8601;
use uuid::Uuid;

use crate::erros::ErroApi;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequisicaoCriarNota {
    content: String,
    note_date: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    task_ids: Vec<Uuid>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiltroNotas {
    pub task_id: Option<Uuid>,
}

impl RequisicaoCriarNota {
    pub fn para_entrada(self) -> Result<EntradaCriarNota, ErroApi> {
        let Ok(data) = Date::parse(&self.note_date, &Iso8601::DATE) else {
            return Err(ErroApi::CorpoInvalido);
        };
        // O ISO 8601 também aceita semana e dia do ano; o contrato é só YYYY-MM-DD.
        if data.to_string() != self.note_date {
            return Err(ErroApi::CorpoInvalido);
        }
        let mut tarefas = Vec::new();
        for id in self.task_ids {
            tarefas.push(TarefaId::from(id));
        }
        Ok(EntradaCriarNota {
            conteudo: self.content,
            data,
            tarefas,
        })
    }
}
