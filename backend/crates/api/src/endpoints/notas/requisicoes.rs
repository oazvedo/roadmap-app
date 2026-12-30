use application::notas::casos_de_uso::EntradaNota;
use domain::roadmaps::TarefaId;
use serde::{Deserialize, Serialize};
use time::Date;
use time::format_description::well_known::Iso8601;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::erros::ErroApi;

#[derive(Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequisicaoCriarNota {
    content: String,
    note_date: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    task_ids: Vec<Uuid>,
}

/// O `taskIds` é obrigatório: a falta dele não pode desfazer os vínculos.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequisicaoEditarNota {
    content: String,
    note_date: String,
    task_ids: Vec<Uuid>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiltroNotas {
    pub task_id: Option<Uuid>,
}

impl RequisicaoCriarNota {
    pub fn para_entrada(self) -> Result<EntradaNota, ErroApi> {
        montar_entrada(self.content, &self.note_date, self.task_ids)
    }
}

impl RequisicaoEditarNota {
    pub fn para_entrada(self) -> Result<EntradaNota, ErroApi> {
        montar_entrada(self.content, &self.note_date, self.task_ids)
    }
}

fn montar_entrada(conteudo: String, note_date: &str, task_ids: Vec<Uuid>) -> Result<EntradaNota, ErroApi> {
    let Ok(data) = Date::parse(note_date, &Iso8601::DATE) else {
        return Err(ErroApi::CorpoInvalido);
    };
    // O ISO 8601 também aceita semana e dia do ano; o contrato é só YYYY-MM-DD.
    if data.to_string() != note_date {
        return Err(ErroApi::CorpoInvalido);
    }
    let mut tarefas = Vec::new();
    for id in task_ids {
        tarefas.push(TarefaId::from(id));
    }
    Ok(EntradaNota {
        conteudo,
        data,
        tarefas,
    })
}
