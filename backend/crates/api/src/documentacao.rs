use utoipa::openapi::security::{ApiKey, ApiKeyValue, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::endpoints::autenticacao::cookie;

const AUTENTICACAO_POR_COOKIE: &str = "cookie_de_sessao";

#[derive(OpenApi)]
#[openapi(info(title = "Roadmap API"), modifiers(&CookieDeSessao))]
pub struct Documentacao;

struct CookieDeSessao;

impl Modify for CookieDeSessao {
    fn modify(&self, documento: &mut utoipa::openapi::OpenApi) {
        let valor = ApiKeyValue::new(cookie::NOME);
        let esquema = SecurityScheme::ApiKey(ApiKey::Cookie(valor));
        let componentes = documento.components.get_or_insert_default();
        componentes.add_security_scheme(AUTENTICACAO_POR_COOKIE, esquema);
    }
}
