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
use crate::erros::ErroApi;
use crate::estado_app::EstadoApp;
use crate::extratores::idempotencia::ChaveDaRequisicao;
use crate::extratores::paginacao::Paginacao;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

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
