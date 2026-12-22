use application::compartilhado::ErroAplicacao;
use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use domain::roadmaps::RoadmapId;
use uuid::Uuid;

use super::respostas::{RespostaResumoRoadmap, RespostaRoadmap};
use crate::endpoints::resposta_paginada::RespostaPaginada;
use crate::erros::ErroApi;
use crate::estado_app::EstadoApp;
use crate::extratores::paginacao::Paginacao;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

pub async fn listar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    Paginacao(pagina): Paginacao,
) -> Result<Json<RespostaPaginada<RespostaResumoRoadmap>>, ErroApi> {
    let resultado = estado.roadmaps.listar.executar(usuario.id, pagina).await?;

    Ok(Json(RespostaPaginada::montar(resultado)))
}

pub async fn obter(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<RespostaRoadmap>, ErroApi> {
    let Ok(Path(id)) = id else {
        return Err(ErroAplicacao::RoadmapNaoEncontrado.into());
    };
    let roadmap = estado
        .roadmaps
        .obter
        .executar(usuario.id, RoadmapId::from(id))
        .await?;

    Ok(Json(roadmap.into()))
}
