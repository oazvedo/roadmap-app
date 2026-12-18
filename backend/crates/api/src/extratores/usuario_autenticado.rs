use application::compartilhado::ErroAplicacao;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use domain::compartilhado::UsuarioId;

use crate::erros::ErroApi;

#[derive(Debug, Clone)]
pub struct UsuarioAutenticado {
    pub id: UsuarioId,
    pub email: String,
}

impl<S: Send + Sync> FromRequestParts<S> for UsuarioAutenticado {
    type Rejection = ErroApi;

    async fn from_request_parts(partes: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        match partes.extensions.get::<Self>() {
            Some(usuario) => Ok(usuario.clone()),
            None => Err(ErroAplicacao::NaoAutenticado.into()),
        }
    }
}
