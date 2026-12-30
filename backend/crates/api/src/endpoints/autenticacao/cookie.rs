use application::compartilhado::ErroAplicacao;
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use domain::sessoes::TokenSessao;
use time::Duration;

pub const NOME: &str = "sessao";

pub fn criar(token: String, validade: Duration) -> Cookie<'static> {
    Cookie::build((NOME, token))
        .path("/")
        .http_only(true)
        .secure(true)
        .same_site(SameSite::Lax)
        .max_age(validade)
        .build()
}

pub fn para_remover() -> Cookie<'static> {
    Cookie::build(NOME).path("/").build()
}

pub fn ler_token(cookies: &CookieJar) -> Result<TokenSessao, ErroAplicacao> {
    match cookies.get(NOME) {
        Some(cookie) => Ok(TokenSessao::new(cookie.value().to_string())),
        None => Err(ErroAplicacao::NaoAutenticado),
    }
}
