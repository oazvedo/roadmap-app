use application::roadmaps::casos_de_uso::EntradaMudarStatusTarefa;
use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;

use super::caminho::{CaminhoDaTarefa, responder_com_roadmap};
use super::requisicoes::RequisicaoStatusTarefa;
use super::respostas::RespostaRoadmap;
use crate::erros::ErroApi;
use crate::estado_app::EstadoApp;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

pub async fn mudar_status(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    CaminhoDaTarefa {
        roadmap_id,
        tarefa_id,
    }: CaminhoDaTarefa,
    corpo: Result<Json<RequisicaoStatusTarefa>, JsonRejection>,
) -> Result<Json<RespostaRoadmap>, ErroApi> {
    let Json(requisicao) = corpo?;
    let entrada = EntradaMudarStatusTarefa {
        usuario_id: usuario.id,
        roadmap_id,
        tarefa_id,
        status: requisicao.status.into(),
    };
    estado.roadmaps.trilha.mudar_tarefa.executar(entrada).await?;
    responder_com_roadmap(&estado, usuario.id, roadmap_id).await
}
