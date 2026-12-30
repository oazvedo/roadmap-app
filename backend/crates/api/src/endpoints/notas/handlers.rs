use application::compartilhado::{ErroAplicacao, RequisicaoIdempotente};
use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{Method, StatusCode, Uri};
use domain::notas::NotaId;
use domain::roadmaps::TarefaId;
use uuid::Uuid;

use super::requisicoes::{FiltroNotas, RequisicaoCriarNota, RequisicaoEditarNota};
use super::respostas::RespostaNota;
use crate::endpoints::resposta_paginada::RespostaPaginada;
use crate::endpoints::roadmaps::requisicoes::hash_do_corpo;
use crate::erros::{CorpoErro, ErroApi};
use crate::estado_app::EstadoApp;
use crate::extratores::idempotencia::ChaveDaRequisicao;
use crate::extratores::paginacao::Paginacao;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

#[utoipa::path(
    post,
    path = "/notes",
    tag = "notas",
    params(("Idempotency-Key" = Uuid, Header)),
    request_body = RequisicaoCriarNota,
    responses((status = 201, body = RespostaNota), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn criar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    ChaveDaRequisicao(chave): ChaveDaRequisicao,
    uri: Uri,
    corpo: Result<Json<RequisicaoCriarNota>, JsonRejection>,
) -> Result<(StatusCode, Json<RespostaNota>), ErroApi> {
    let Json(requisicao) = corpo?;
    let idempotente = RequisicaoIdempotente {
        usuario_id: usuario.id,
        chave,
        metodo: Method::POST.to_string(),
        caminho: uri.path().to_string(),
        hash_do_corpo: hash_do_corpo(&requisicao)?,
    };
    let entrada = requisicao.para_entrada()?;
    let nota = estado.notas.criar.executar(idempotente, entrada).await?;

    Ok((StatusCode::CREATED, Json(nota.into())))
}

#[utoipa::path(
    get,
    path = "/notes",
    tag = "notas",
    params(("taskId" = Option<Uuid>, Query), ("page" = Option<u32>, Query), ("pageSize" = Option<u32>, Query)),
    responses((status = 200, body = RespostaPaginada<RespostaNota>), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn listar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    Paginacao(pagina): Paginacao,
    filtro: Result<Query<FiltroNotas>, QueryRejection>,
) -> Result<Json<RespostaPaginada<RespostaNota>>, ErroApi> {
    let Ok(Query(filtro)) = filtro else {
        return Err(ErroAplicacao::FiltroInvalido.into());
    };
    let tarefa_id = filtro.task_id.map(TarefaId::from);
    let resultado = estado
        .notas
        .listar
        .executar(usuario.id, tarefa_id, pagina)
        .await?;

    Ok(Json(RespostaPaginada::montar(resultado)))
}

#[utoipa::path(
    put,
    path = "/notes/{id}",
    tag = "notas",
    params(("id" = Uuid, Path)),
    request_body = RequisicaoEditarNota,
    responses((status = 200, body = RespostaNota), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn editar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    id: Result<Path<Uuid>, PathRejection>,
    corpo: Result<Json<RequisicaoEditarNota>, JsonRejection>,
) -> Result<Json<RespostaNota>, ErroApi> {
    let id = ler_id(id)?;
    let Json(requisicao) = corpo?;
    let entrada = requisicao.para_entrada()?;
    let nota = estado.notas.editar.executar(usuario.id, id, entrada).await?;

    Ok(Json(nota.into()))
}

#[utoipa::path(
    delete,
    path = "/notes/{id}",
    tag = "notas",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn excluir(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, ErroApi> {
    let id = ler_id(id)?;
    estado.notas.excluir.executar(usuario.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

fn ler_id(id: Result<Path<Uuid>, PathRejection>) -> Result<NotaId, ErroApi> {
    let Ok(Path(id)) = id else {
        return Err(ErroAplicacao::NotaNaoEncontrada.into());
    };
    Ok(NotaId::from(id))
}
