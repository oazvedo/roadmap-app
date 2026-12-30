use application::compartilhado::RequisicaoIdempotente;
use application::roadmaps::casos_de_uso::EntradaRegenerarFase;
use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::Method;

use super::caminho::{CaminhoDaFase, responder_com_roadmap};
use super::requisicoes::{RequisicaoRegenerarFase, hash_do_corpo};
use super::respostas::RespostaRoadmap;
use crate::erros::{CorpoErro, ErroApi};
use crate::estado_app::EstadoApp;
use crate::extratores::idempotencia::ChaveDaRequisicao;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

#[utoipa::path(
    post,
    path = "/roadmaps/{id}/phases/{fase_id}/regenerate",
    tag = "fases",
    params(("id" = Uuid, Path), ("fase_id" = Uuid, Path), ("Idempotency-Key" = Uuid, Header)),
    request_body = Option<RequisicaoRegenerarFase>,
    responses((status = 200, body = RespostaRoadmap), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn regenerar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    CaminhoDaFase { roadmap_id, fase_id }: CaminhoDaFase,
    ChaveDaRequisicao(chave): ChaveDaRequisicao,
    corpo: Result<Option<Json<RequisicaoRegenerarFase>>, JsonRejection>,
) -> Result<Json<RespostaRoadmap>, ErroApi> {
    let Json(requisicao) = corpo?.unwrap_or_default();
    let caminho = format!(
        "/roadmaps/{}/phases/{}/regenerate",
        roadmap_id.para_uuid(),
        fase_id.para_uuid()
    );
    let idempotente = RequisicaoIdempotente {
        usuario_id: usuario.id,
        chave,
        metodo: Method::POST.to_string(),
        caminho,
        hash_do_corpo: hash_do_corpo(&requisicao)?,
    };
    let entrada = EntradaRegenerarFase {
        usuario_id: usuario.id,
        roadmap_id,
        fase_id,
        instrucao: requisicao.instructions,
    };
    estado.roadmaps.regenerar.executar(idempotente, entrada).await?;
    responder_com_roadmap(&estado, usuario.id, roadmap_id).await
}
