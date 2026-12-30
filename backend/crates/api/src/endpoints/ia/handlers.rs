use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;

use super::requisicoes::RequisicaoConfigIa;
use super::respostas::RespostaConfigIa;
use crate::erros::{CorpoErro, ErroApi};
use crate::estado_app::EstadoApp;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

#[utoipa::path(
    get,
    path = "/ai-config",
    tag = "chave de IA",
    responses((status = 200, body = RespostaConfigIa), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn obter(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
) -> Result<Json<RespostaConfigIa>, ErroApi> {
    let config = estado.ia.obter.executar(usuario.id).await?;

    Ok(Json(config.into()))
}

#[utoipa::path(
    put,
    path = "/ai-config",
    tag = "chave de IA",
    request_body = RequisicaoConfigIa,
    responses((status = 200, body = RespostaConfigIa), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn salvar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    corpo: Result<Json<RequisicaoConfigIa>, JsonRejection>,
) -> Result<Json<RespostaConfigIa>, ErroApi> {
    let Json(requisicao) = corpo?;
    let entrada = requisicao.para_entrada(usuario.id);
    let config = estado.ia.salvar.executar(entrada).await?;

    Ok(Json(config.into()))
}

#[utoipa::path(
    delete,
    path = "/ai-config",
    tag = "chave de IA",
    responses((status = 204), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn remover(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
) -> Result<StatusCode, ErroApi> {
    estado.ia.remover.executar(usuario.id).await?;

    Ok(StatusCode::NO_CONTENT)
}
