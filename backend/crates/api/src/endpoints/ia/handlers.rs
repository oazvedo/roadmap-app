use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;

use super::requisicoes::RequisicaoConfigIa;
use super::respostas::RespostaConfigIa;
use crate::erros::ErroApi;
use crate::estado_app::EstadoApp;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

pub async fn obter(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
) -> Result<Json<RespostaConfigIa>, ErroApi> {
    let config = estado.ia.obter.executar(usuario.id).await?;

    Ok(Json(config.into()))
}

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

pub async fn remover(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
) -> Result<StatusCode, ErroApi> {
    estado.ia.remover.executar(usuario.id).await?;

    Ok(StatusCode::NO_CONTENT)
}
