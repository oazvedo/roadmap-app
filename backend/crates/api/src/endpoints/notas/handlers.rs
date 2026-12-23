use application::compartilhado::{ErroAplicacao, RequisicaoIdempotente};
use axum::Json;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Query, State};
use axum::http::{Method, StatusCode, Uri};
use domain::roadmaps::TarefaId;

use super::requisicoes::{FiltroNotas, RequisicaoCriarNota};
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
