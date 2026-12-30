use application::compartilhado::ErroAplicacao;
use application::roadmaps::casos_de_uso::EntradaGerarRoadmap;
use domain::compartilhado::UsuarioId;
use domain::roadmaps::StatusTarefa;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use time::Date;
use time::format_description::well_known::Iso8601;
use utoipa::ToSchema;

use crate::erros::ErroApi;

#[derive(Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequisicaoGerarRoadmap {
    current_role: String,
    target_role: String,
    experience_years: Option<u8>,
    #[serde(default)]
    current_stack: Vec<String>,
    weekly_hours: Option<u8>,
    target_date: Option<String>,
    goals: Option<String>,
}

impl RequisicaoGerarRoadmap {
    pub fn para_entrada(self, usuario_id: UsuarioId) -> Result<EntradaGerarRoadmap, ErroApi> {
        let prazo = match &self.target_date {
            Some(texto) => match Date::parse(texto, &Iso8601::DATE) {
                Ok(data) => Some(data),
                Err(_) => return Err(ErroApi::CorpoInvalido),
            },
            None => None,
        };

        Ok(EntradaGerarRoadmap {
            usuario_id,
            chave_idempotencia: None,
            cargo_atual: self.current_role,
            cargo_alvo: self.target_role,
            anos_experiencia: self.experience_years,
            stack: self.current_stack,
            horas_por_semana: self.weekly_hours,
            prazo,
            objetivos: self.goals,
        })
    }
}

/// Calculado sobre os campos lidos: espaços e ordem no JSON não mudam o pedido.
pub fn hash_do_corpo(requisicao: &impl Serialize) -> Result<String, ErroAplicacao> {
    let bytes = match serde_json::to_vec(requisicao) {
        Ok(bytes) => bytes,
        Err(erro) => return Err(ErroAplicacao::Inesperado(erro.to_string())),
    };
    let mut hash = String::new();
    for byte in Sha256::digest(bytes) {
        hash.push_str(&format!("{byte:02x}"));
    }
    Ok(hash)
}

#[derive(Default, Deserialize, Serialize, ToSchema)]
pub struct RequisicaoRegenerarFase {
    pub instructions: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequisicaoAceitarFase {
    #[serde(default)]
    pub archive_active: bool,
}

#[derive(Deserialize, ToSchema)]
pub struct RequisicaoStatusTarefa {
    pub status: StatusPedido,
}

/// Os status que a pessoa pode escolher.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum StatusPedido {
    Todo,
    Done,
    Skipped,
}

impl From<StatusPedido> for StatusTarefa {
    fn from(status: StatusPedido) -> Self {
        match status {
            StatusPedido::Todo => Self::Todo,
            StatusPedido::Done => Self::Done,
            StatusPedido::Skipped => Self::Skipped,
        }
    }
}
