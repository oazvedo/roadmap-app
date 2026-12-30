use application::compartilhado::ErroAplicacao;
use application::roadmaps::casos_de_uso::{EntradaEditarFase, EntradaEscreverFase};
use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use domain::roadmaps::{FaseId, RoadmapId};
use uuid::Uuid;

use super::caminho::{CaminhoDaFase, responder_com_roadmap};
use super::requisicoes_edicao::{RequisicaoConteudoFase, RequisicaoEditarFase, RequisicaoOrdemFases};
use super::respostas::RespostaRoadmap;
use crate::erros::{CorpoErro, ErroApi};
use crate::estado_app::EstadoApp;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

#[utoipa::path(
    put,
    path = "/roadmaps/{id}/phases/{fase_id}",
    tag = "fases",
    params(("id" = Uuid, Path), ("fase_id" = Uuid, Path)),
    request_body = RequisicaoEditarFase,
    responses((status = 200, body = RespostaRoadmap), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn editar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    CaminhoDaFase { roadmap_id, fase_id }: CaminhoDaFase,
    corpo: Result<Json<RequisicaoEditarFase>, JsonRejection>,
) -> Result<Json<RespostaRoadmap>, ErroApi> {
    let Json(requisicao) = corpo?;
    let entrada = EntradaEditarFase {
        usuario_id: usuario.id,
        roadmap_id,
        fase_id,
        atualizada_em: requisicao.updated_at,
        conteudo: requisicao.conteudo.para_entrada()?,
    };
    estado.roadmaps.trilha.editar.executar(entrada).await?;
    responder_com_roadmap(&estado, usuario.id, roadmap_id).await
}

#[utoipa::path(
    put,
    path = "/roadmaps/{id}/phases/{fase_id}/manual",
    tag = "fases",
    params(("id" = Uuid, Path), ("fase_id" = Uuid, Path)),
    request_body = RequisicaoConteudoFase,
    responses((status = 200, body = RespostaRoadmap), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn escrever(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    CaminhoDaFase { roadmap_id, fase_id }: CaminhoDaFase,
    corpo: Result<Json<RequisicaoConteudoFase>, JsonRejection>,
) -> Result<Json<RespostaRoadmap>, ErroApi> {
    let Json(requisicao) = corpo?;
    let entrada = EntradaEscreverFase {
        usuario_id: usuario.id,
        roadmap_id,
        fase_id,
        conteudo: requisicao.para_entrada()?,
    };
    estado.roadmaps.trilha.escrever.executar(entrada).await?;
    responder_com_roadmap(&estado, usuario.id, roadmap_id).await
}

#[utoipa::path(
    put,
    path = "/roadmaps/{id}/phases/order",
    tag = "fases",
    params(("id" = Uuid, Path)),
    request_body = RequisicaoOrdemFases,
    responses((status = 200, body = RespostaRoadmap), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn reordenar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    id: Result<Path<Uuid>, PathRejection>,
    corpo: Result<Json<RequisicaoOrdemFases>, JsonRejection>,
) -> Result<Json<RespostaRoadmap>, ErroApi> {
    let Ok(Path(id)) = id else {
        return Err(ErroAplicacao::RoadmapNaoEncontrado.into());
    };
    let Json(requisicao) = corpo?;
    let roadmap_id = RoadmapId::from(id);
    let mut ids = Vec::new();
    for id in requisicao.phase_ids {
        ids.push(FaseId::from(id));
    }
    let reordenar = &estado.roadmaps.trilha.reordenar;
    reordenar.executar(usuario.id, roadmap_id, &ids).await?;
    responder_com_roadmap(&estado, usuario.id, roadmap_id).await
}
