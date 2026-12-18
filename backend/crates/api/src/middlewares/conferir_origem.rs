use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method, header};
use axum::middleware::Next;
use axum::response::Response;

use crate::erros::ErroApi;

pub async fn conferir_origem(
    State(origem_permitida): State<HeaderValue>,
    requisicao: Request,
    proximo: Next,
) -> Result<Response, ErroApi> {
    let altera_dados =
        [Method::POST, Method::PUT, Method::PATCH, Method::DELETE].contains(requisicao.method());
    let origem = requisicao.headers().get(header::ORIGIN);

    if altera_dados && origem != Some(&origem_permitida) {
        return Err(ErroApi::OrigemProibida);
    }
    Ok(proximo.run(requisicao).await)
}
