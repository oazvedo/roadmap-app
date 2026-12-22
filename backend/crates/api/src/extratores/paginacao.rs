use application::compartilhado::{ErroAplicacao, RequisicaoPagina};
use axum::extract::{FromRequestParts, Query};
use axum::http::request::Parts;
use serde::Deserialize;

use crate::erros::ErroApi;

const PAGINA_PADRAO: u32 = 1;
const TAMANHO_PADRAO: u32 = 20;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParametrosPagina {
    page: Option<u32>,
    page_size: Option<u32>,
}

/// `?page=` e `?pageSize=` já validados (docs/10 §5).
pub struct Paginacao(pub RequisicaoPagina);

impl<S: Send + Sync> FromRequestParts<S> for Paginacao {
    type Rejection = ErroApi;

    async fn from_request_parts(partes: &mut Parts, estado: &S) -> Result<Self, Self::Rejection> {
        let Ok(Query(parametros)) = Query::<ParametrosPagina>::from_request_parts(partes, estado).await
        else {
            return Err(ErroAplicacao::PaginacaoInvalida.into());
        };
        let requisicao = RequisicaoPagina::new(
            parametros.page.unwrap_or(PAGINA_PADRAO),
            parametros.page_size.unwrap_or(TAMANHO_PADRAO),
        )?;
        Ok(Self(requisicao))
    }
}
