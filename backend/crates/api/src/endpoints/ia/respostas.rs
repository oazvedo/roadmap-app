use domain::ia::ConfigLlm;
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RespostaConfigIa {
    provider: &'static str,
    model: Option<String>,
    base_url: Option<String>,
    masked_key: String,
    status: &'static str,
    #[serde(with = "time::serde::rfc3339::option")]
    last_tested_at: Option<OffsetDateTime>,
}

impl From<ConfigLlm> for RespostaConfigIa {
    fn from(config: ConfigLlm) -> Self {
        Self {
            provider: config.provedor().como_texto(),
            model: config.modelo().map(str::to_string),
            base_url: config.url_base().map(|url| url.como_texto().to_string()),
            masked_key: config.chave_mascarada().como_texto().to_string(),
            status: config.status().como_texto(),
            last_tested_at: config.testada_em(),
        }
    }
}
