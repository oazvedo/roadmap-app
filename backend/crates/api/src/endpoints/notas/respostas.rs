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
    /// Sempre vazia até a nota poder ser ligada a tarefas.
    tasks: Vec<()>,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    updated_at: OffsetDateTime,
}

impl From<DetalhesNota> for RespostaNota {
    fn from(nota: DetalhesNota) -> Self {
        Self {
            id: nota.id,
            content: nota.conteudo,
            note_date: nota.data.to_string(),
            tasks: Vec::new(),
            created_at: nota.criada_em,
            updated_at: nota.atualizada_em,
        }
    }
}
