use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method, header};
use axum::middleware::Next;
use axum::response::Response;

use crate::erros::ErroApi;

pub async fn conferir_origem(
    State(origens_aceitas): State<Vec<HeaderValue>>,
    requisicao: Request,
    proximo: Next,
) -> Result<Response, ErroApi> {
    let altera_dados =
        [Method::POST, Method::PUT, Method::PATCH, Method::DELETE].contains(requisicao.method());
    let origem_aceita = match requisicao.headers().get(header::ORIGIN) {
        Some(origem) => origens_aceitas.contains(origem),
        None => false,
    };

    if altera_dados && !origem_aceita {
        return Err(ErroApi::OrigemProibida);
    }
    Ok(proximo.run(requisicao).await)
}
