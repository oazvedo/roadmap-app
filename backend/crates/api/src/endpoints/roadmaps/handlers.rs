use application::compartilhado::{ErroAplicacao, RequisicaoIdempotente};
use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::{Method, StatusCode, Uri};
use domain::roadmaps::RoadmapId;
use uuid::Uuid;

use super::requisicoes::{RequisicaoGerarRoadmap, hash_do_corpo};
use super::respostas::{RespostaResumoRoadmap, RespostaRoadmap};
use crate::endpoints::resposta_paginada::RespostaPaginada;
use crate::erros::ErroApi;
use crate::estado_app::EstadoApp;
use crate::extratores::idempotencia::ChaveDaRequisicao;
use crate::extratores::paginacao::Paginacao;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

pub async fn gerar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    ChaveDaRequisicao(chave): ChaveDaRequisicao,
    uri: Uri,
    corpo: Result<Json<RequisicaoGerarRoadmap>, JsonRejection>,
) -> Result<(StatusCode, Json<RespostaRoadmap>), ErroApi> {
    let Json(requisicao) = corpo?;
    let idempotente = RequisicaoIdempotente {
        usuario_id: usuario.id,
        chave,
        metodo: Method::POST.to_string(),
        caminho: uri.path().to_string(),
        hash_do_corpo: hash_do_corpo(&requisicao)?,
    };
    let entrada = requisicao.para_entrada(usuario.id)?;
    let id = estado.roadmaps.solicitar.executar(idempotente, entrada).await?;
    let roadmap = estado.roadmaps.obter.executar(usuario.id, id).await?;

    Ok((StatusCode::CREATED, Json(roadmap.into())))
}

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
