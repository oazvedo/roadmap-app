use application::ia::casos_de_uso::EntradaSalvarConfigLlm;
use domain::compartilhado::UsuarioId;
use serde::Deserialize;
use utoipa::ToSchema;

// Sem Debug de propósito: o corpo carrega a chave.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequisicaoConfigIa {
    provider: String,
    model: Option<String>,
    base_url: Option<String>,
    api_key: String,
    #[serde(default)]
    save_even_if_unverified: bool,
}

impl RequisicaoConfigIa {
    pub fn para_entrada(self, usuario_id: UsuarioId) -> EntradaSalvarConfigLlm {
        EntradaSalvarConfigLlm {
            usuario_id,
            provedor: self.provider,
            modelo: self.model,
            url_base: self.base_url,
            chave: self.api_key,
            salvar_mesmo_sem_verificar: self.save_even_if_unverified,
        }
    }
}
