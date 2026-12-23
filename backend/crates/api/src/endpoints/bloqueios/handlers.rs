use application::compartilhado::ErroAplicacao;
use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use domain::bloqueios::StatusBloqueio;

use super::requisicoes::FiltroBloqueios;
use super::respostas::RespostaBloqueio;
use crate::endpoints::resposta_paginada::RespostaPaginada;
use crate::erros::ErroApi;
use crate::estado_app::EstadoApp;
use crate::extratores::paginacao::Paginacao;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

pub async fn listar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    Paginacao(pagina): Paginacao,
    filtro: Result<Query<FiltroBloqueios>, QueryRejection>,
) -> Result<Json<RespostaPaginada<RespostaBloqueio>>, ErroApi> {
    let status = ler_status(filtro)?;
    let resultado = estado
        .bloqueios
        .listar
        .executar(usuario.id, status, pagina)
        .await?;

    Ok(Json(RespostaPaginada::montar(resultado)))
}

fn ler_status(filtro: Result<Query<FiltroBloqueios>, QueryRejection>) -> Result<StatusBloqueio, ErroApi> {
    let Ok(Query(filtro)) = filtro else {
        return Err(ErroAplicacao::FiltroInvalido.into());
    };
    let Some(texto) = filtro.status else {
        return Ok(StatusBloqueio::Open);
    };
    match StatusBloqueio::de_texto(&texto) {
        Some(status) => Ok(status),
        None => Err(ErroAplicacao::FiltroInvalido.into()),
    }
}
