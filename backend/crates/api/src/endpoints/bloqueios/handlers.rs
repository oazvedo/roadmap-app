use application::compartilhado::ErroAplicacao;
use axum::Json;
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use domain::bloqueios::{BloqueioId, StatusBloqueio};
use uuid::Uuid;

use super::requisicoes::FiltroBloqueios;
use super::respostas::{RespostaBloqueio, RespostaResumo};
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

pub async fn resumir(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
) -> Result<Json<RespostaResumo>, ErroApi> {
    let resumo = estado.bloqueios.resumir.executar(usuario.id).await?;

    Ok(Json(resumo.into()))
}

pub async fn resolver(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<RespostaBloqueio>, ErroApi> {
    let id = ler_id(id)?;
    let bloqueio = estado.bloqueios.resolver.executar(usuario.id, id).await?;

    Ok(Json(bloqueio.into()))
}

fn ler_id(id: Result<Path<Uuid>, PathRejection>) -> Result<BloqueioId, ErroApi> {
    let Ok(Path(id)) = id else {
        return Err(ErroAplicacao::BloqueioNaoEncontrado.into());
    };
    Ok(BloqueioId::from(id))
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
