use application::roadmaps::casos_de_uso::EntradaAceitarFase;
use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;

use super::caminho::{CaminhoDaFase, responder_com_roadmap};
use super::requisicoes::RequisicaoAceitarFase;
use super::respostas::RespostaRoadmap;
use crate::erros::{CorpoErro, ErroApi};
use crate::estado_app::EstadoApp;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

#[utoipa::path(
    post,
    path = "/roadmaps/{id}/phases/{fase_id}/accept",
    tag = "fases",
    params(("id" = Uuid, Path), ("fase_id" = Uuid, Path)),
    request_body = Option<RequisicaoAceitarFase>,
    responses((status = 200, body = RespostaRoadmap), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn aceitar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    CaminhoDaFase { roadmap_id, fase_id }: CaminhoDaFase,
    corpo: Result<Option<Json<RequisicaoAceitarFase>>, JsonRejection>,
) -> Result<Json<RespostaRoadmap>, ErroApi> {
    let arquivar_ativo = match corpo? {
        Some(Json(requisicao)) => requisicao.archive_active,
        None => false,
    };
    let entrada = EntradaAceitarFase {
        usuario_id: usuario.id,
        roadmap_id,
        fase_id,
        arquivar_ativo,
    };
    estado.roadmaps.trilha.aceitar.executar(entrada).await?;
    responder_com_roadmap(&estado, usuario.id, roadmap_id).await
}

#[utoipa::path(
    post,
    path = "/roadmaps/{id}/phases/{fase_id}/reject",
    tag = "fases",
    params(("id" = Uuid, Path), ("fase_id" = Uuid, Path)),
    responses((status = 200, body = RespostaRoadmap), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn rejeitar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    CaminhoDaFase { roadmap_id, fase_id }: CaminhoDaFase,
) -> Result<Json<RespostaRoadmap>, ErroApi> {
    let rejeitar = &estado.roadmaps.trilha.rejeitar;
    rejeitar.executar(usuario.id, roadmap_id, fase_id).await?;
    responder_com_roadmap(&estado, usuario.id, roadmap_id).await
}

#[utoipa::path(
    post,
    path = "/roadmaps/{id}/phases/{fase_id}/complete",
    tag = "fases",
    params(("id" = Uuid, Path), ("fase_id" = Uuid, Path)),
    responses((status = 200, body = RespostaRoadmap), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn concluir(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    CaminhoDaFase { roadmap_id, fase_id }: CaminhoDaFase,
) -> Result<Json<RespostaRoadmap>, ErroApi> {
    let concluir = &estado.roadmaps.trilha.concluir;
    concluir.executar(usuario.id, roadmap_id, fase_id).await?;
    responder_com_roadmap(&estado, usuario.id, roadmap_id).await
}
