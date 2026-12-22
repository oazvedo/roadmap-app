use application::roadmaps::casos_de_uso::EntradaAceitarFase;
use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;

use super::caminho::{CaminhoDaFase, responder_com_roadmap};
use super::requisicoes::RequisicaoAceitarFase;
use super::respostas::RespostaRoadmap;
use crate::erros::ErroApi;
use crate::estado_app::EstadoApp;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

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

pub async fn rejeitar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    CaminhoDaFase { roadmap_id, fase_id }: CaminhoDaFase,
) -> Result<Json<RespostaRoadmap>, ErroApi> {
    let rejeitar = &estado.roadmaps.trilha.rejeitar;
    rejeitar.executar(usuario.id, roadmap_id, fase_id).await?;
    responder_com_roadmap(&estado, usuario.id, roadmap_id).await
}

pub async fn concluir(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    CaminhoDaFase { roadmap_id, fase_id }: CaminhoDaFase,
) -> Result<Json<RespostaRoadmap>, ErroApi> {
    let concluir = &estado.roadmaps.trilha.concluir;
    concluir.executar(usuario.id, roadmap_id, fase_id).await?;
    responder_com_roadmap(&estado, usuario.id, roadmap_id).await
}
