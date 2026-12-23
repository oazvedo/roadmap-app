use application::notas::leitura::DetalhesNota;
use serde::Serialize;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RespostaNota {
    id: Uuid,
    content: String,
    note_date: String,
    tasks: Vec<RespostaTarefaDaNota>,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

#[derive(Serialize)]
struct RespostaTarefaDaNota {
    id: Uuid,
    title: String,
}

impl From<DetalhesNota> for RespostaNota {
    fn from(nota: DetalhesNota) -> Self {
        let mut tasks = Vec::new();
        for tarefa in nota.tarefas {
            tasks.push(RespostaTarefaDaNota {
                id: tarefa.id,
                title: tarefa.titulo,
            });
        }
        Self {
            id: nota.id,
            content: nota.conteudo,
            note_date: nota.data.to_string(),
            tasks,
            created_at: nota.criada_em,
            updated_at: nota.atualizada_em,
        }
    }
}
