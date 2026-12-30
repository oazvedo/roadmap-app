use application::autenticacao::casos_de_uso::SessaoAberta;
use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;

use super::cookie;
use super::requisicoes::{RequisicaoCadastro, RequisicaoLogin};
use super::respostas::RespostaUsuario;
use crate::erros::{CorpoErro, ErroApi};
use crate::estado_app::EstadoApp;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

type RespostaComSessao = (CookieJar, Json<RespostaUsuario>);

#[utoipa::path(
    post,
    path = "/auth/signup",
    tag = "autenticacao",
    request_body = RequisicaoCadastro,
    responses((status = 201, body = RespostaUsuario), (status = "4XX", body = CorpoErro))
)]
pub async fn cadastrar(
    State(estado): State<EstadoApp>,
    corpo: Result<Json<RequisicaoCadastro>, JsonRejection>,
) -> Result<(StatusCode, RespostaComSessao), ErroApi> {
    let Json(requisicao) = corpo?;
    let sessao = estado.cadastrar.executar(requisicao.into()).await?;

    Ok((StatusCode::CREATED, responder_com_sessao(sessao)))
}

#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "autenticacao",
    request_body = RequisicaoLogin,
    responses((status = 200, body = RespostaUsuario), (status = "4XX", body = CorpoErro))
)]
pub async fn entrar(
    State(estado): State<EstadoApp>,
    corpo: Result<Json<RequisicaoLogin>, JsonRejection>,
) -> Result<RespostaComSessao, ErroApi> {
    let Json(requisicao) = corpo?;
    let sessao = estado.entrar.executar(requisicao.into()).await?;

    Ok(responder_com_sessao(sessao))
}

#[utoipa::path(
    post,
    path = "/auth/logout",
    tag = "autenticacao",
    responses((status = 204), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn sair(
    State(estado): State<EstadoApp>,
    cookies: CookieJar,
) -> Result<(StatusCode, CookieJar), ErroApi> {
    let token = cookie::ler_token(&cookies)?;
    estado.sair.executar(token).await?;

    Ok((StatusCode::NO_CONTENT, cookies.remove(cookie::para_remover())))
}

#[utoipa::path(
    get,
    path = "/auth/me",
    tag = "autenticacao",
    responses((status = 200, body = RespostaUsuario), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn usuario_atual(usuario: UsuarioAutenticado) -> Json<RespostaUsuario> {
    Json(RespostaUsuario {
        id: usuario.id.para_uuid(),
        email: usuario.email,
    })
}

fn responder_com_sessao(sessao: SessaoAberta) -> RespostaComSessao {
    let token = sessao.token.expor().to_string();
    let cookies = CookieJar::new().add(cookie::criar(token, sessao.validade));
    let resposta = RespostaUsuario {
        id: sessao.usuario_id.para_uuid(),
        email: sessao.email.como_texto().to_string(),
    };

    (cookies, Json(resposta))
}
