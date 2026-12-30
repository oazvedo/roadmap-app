use application::roadmaps::casos_de_uso::EntradaMudarStatusTarefa;
use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;

use super::caminho::{CaminhoDaTarefa, responder_com_roadmap};
use super::requisicoes::RequisicaoStatusTarefa;
use super::respostas::RespostaRoadmap;
use crate::erros::{CorpoErro, ErroApi};
use crate::estado_app::EstadoApp;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

#[utoipa::path(
    put,
    path = "/roadmaps/{id}/tasks/{tarefa_id}/status",
    tag = "tarefas",
    params(("id" = Uuid, Path), ("tarefa_id" = Uuid, Path)),
    request_body = RequisicaoStatusTarefa,
    responses((status = 200, body = RespostaRoadmap), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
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
