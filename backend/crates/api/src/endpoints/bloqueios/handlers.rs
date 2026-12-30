use application::compartilhado::{ErroAplicacao, RequisicaoIdempotente};
use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{Method, StatusCode, Uri};
use domain::bloqueios::{BloqueioId, StatusBloqueio};
use domain::roadmaps::{ErroTrilha, TarefaId};
use uuid::Uuid;

use super::requisicoes::{FiltroBloqueios, RequisicaoAdicionarSugestao};
use super::respostas::{RespostaAnalise, RespostaBloqueio, RespostaResumo};
use crate::endpoints::resposta_paginada::RespostaPaginada;
use crate::endpoints::roadmaps::requisicoes::hash_do_corpo;
use crate::endpoints::roadmaps::respostas::RespostaTarefa;
use crate::erros::{CorpoErro, ErroApi};
use crate::estado_app::EstadoApp;
use crate::extratores::idempotencia::ChaveDaRequisicao;
use crate::extratores::paginacao::Paginacao;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

#[utoipa::path(
    get,
    path = "/blockers",
    tag = "bloqueios",
    params(("status" = Option<String>, Query), ("page" = Option<u32>, Query), ("pageSize" = Option<u32>, Query)),
    responses((status = 200, body = RespostaPaginada<RespostaBloqueio>), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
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

#[utoipa::path(
    get,
    path = "/blockers/summary",
    tag = "bloqueios",
    responses((status = 200, body = RespostaResumo), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn resumir(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
) -> Result<Json<RespostaResumo>, ErroApi> {
    let resumo = estado.bloqueios.resumir.executar(usuario.id).await?;

    Ok(Json(resumo.into()))
}

#[utoipa::path(
    post,
    path = "/blockers/analyses",
    tag = "bloqueios",
    params(("Idempotency-Key" = Uuid, Header)),
    responses((status = 201, body = RespostaAnalise), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn analisar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    ChaveDaRequisicao(chave): ChaveDaRequisicao,
    uri: Uri,
) -> Result<(StatusCode, Json<RespostaAnalise>), ErroApi> {
    let idempotente = RequisicaoIdempotente {
        usuario_id: usuario.id,
        chave,
        metodo: Method::POST.to_string(),
        caminho: uri.path().to_string(),
        hash_do_corpo: hash_do_corpo(&())?,
    };
    let saldo = estado.bloqueios.analisar.executar(idempotente).await?;

    Ok((StatusCode::CREATED, Json(saldo.into())))
}

#[utoipa::path(
    post,
    path = "/blockers/{id}/resolve",
    tag = "bloqueios",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = RespostaBloqueio), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn resolver(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<RespostaBloqueio>, ErroApi> {
    let id = ler_id(id)?;
    let bloqueio = estado.bloqueios.resolver.executar(usuario.id, id).await?;

    Ok(Json(bloqueio.into()))
}

#[utoipa::path(
    post,
    path = "/blockers/{id}/tasks",
    tag = "bloqueios",
    params(("id" = Uuid, Path), ("Idempotency-Key" = Uuid, Header)),
    request_body = RequisicaoAdicionarSugestao,
    responses((status = 201, body = RespostaTarefa), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn adicionar_tarefa(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    ChaveDaRequisicao(chave): ChaveDaRequisicao,
    id: Result<Path<Uuid>, PathRejection>,
    corpo: Result<Json<RequisicaoAdicionarSugestao>, JsonRejection>,
) -> Result<(StatusCode, Json<RespostaTarefa>), ErroApi> {
    let id = ler_id(id)?;
    let Json(requisicao) = corpo?;
    let idempotente = RequisicaoIdempotente {
        usuario_id: usuario.id,
        chave,
        metodo: Method::POST.to_string(),
        caminho: format!("/blockers/{}/tasks", id.para_uuid()),
        hash_do_corpo: hash_do_corpo(&requisicao)?,
    };
    let tarefa = estado
        .bloqueios
        .adicionar_sugestao
        .executar(idempotente, id, &requisicao.suggestion)
        .await?;

    Ok((StatusCode::CREATED, Json(tarefa.into())))
}

#[utoipa::path(
    delete,
    path = "/blockers/{id}/tasks/{tarefa_id}",
    tag = "bloqueios",
    params(("id" = Uuid, Path), ("tarefa_id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn desfazer_tarefa(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    ids: Result<Path<(Uuid, Uuid)>, PathRejection>,
) -> Result<StatusCode, ErroApi> {
    let Ok(Path((id, tarefa_id))) = ids else {
        return Err(ErroAplicacao::Trilha(ErroTrilha::TarefaNaoEncontrada).into());
    };
    estado
        .bloqueios
        .desfazer_sugestao
        .executar(usuario.id, BloqueioId::from(id), TarefaId::from(tarefa_id))
        .await?;

    Ok(StatusCode::NO_CONTENT)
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
