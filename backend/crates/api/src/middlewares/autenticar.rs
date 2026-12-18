use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum_extra::extract::CookieJar;

use crate::endpoints::autenticacao::cookie;
use crate::erros::ErroApi;
use crate::estado_app::EstadoApp;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

pub async fn autenticar(
    State(estado): State<EstadoApp>,
    cookies: CookieJar,
    mut requisicao: Request,
    proximo: Next,
) -> Result<Response, ErroApi> {
    let token = cookie::ler_token(&cookies)?;
    let valor_do_token = token.expor().to_string();
    let saida = estado.buscar_usuario_da_sessao.executar(token).await?;
    requisicao.extensions_mut().insert(UsuarioAutenticado {
        id: saida.usuario_id,
        email: saida.email.como_texto().to_string(),
    });

    let resposta = proximo.run(requisicao).await;
    let Some(validade) = saida.renovada_por else {
        return Ok(resposta);
    };
    let renovado = CookieJar::new().add(cookie::criar(valor_do_token, validade));
    Ok((renovado, resposta).into_response())
}
