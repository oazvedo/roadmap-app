use application::compartilhado::ErroAplicacao;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use domain::compartilhado::ChaveIdempotencia;
use uuid::Uuid;

use crate::erros::ErroApi;

pub const CABECALHO_IDEMPOTENCIA: &str = "idempotency-key";

/// Obrigatória: sem ela, um reenvio geraria e cobraria de novo (docs/10 §6).
pub struct ChaveDaRequisicao(pub ChaveIdempotencia);

impl<S: Send + Sync> FromRequestParts<S> for ChaveDaRequisicao {
    type Rejection = ErroApi;

    async fn from_request_parts(partes: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let texto = partes
            .headers
            .get(CABECALHO_IDEMPOTENCIA)
            .and_then(|valor| valor.to_str().ok());
        let chave = texto.and_then(|texto| Uuid::parse_str(texto).ok());
        match chave {
            Some(chave) => Ok(Self(ChaveIdempotencia::from(chave))),
            None => Err(ErroAplicacao::ChaveIdempotenciaInvalida.into()),
        }
    }
}
