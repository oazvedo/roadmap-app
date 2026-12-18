use application::compartilhado::ErroAplicacao;
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

#[derive(Debug)]
pub enum ErroApi {
    Aplicacao(ErroAplicacao),
    CorpoInvalido,
    OrigemProibida,
}

#[derive(Serialize)]
struct CorpoErro {
    error: DetalheErro,
}

#[derive(Serialize)]
struct DetalheErro {
    code: &'static str,
    message: String,
}

impl From<ErroAplicacao> for ErroApi {
    fn from(erro: ErroAplicacao) -> Self {
        Self::Aplicacao(erro)
    }
}

impl From<JsonRejection> for ErroApi {
    fn from(_: JsonRejection) -> Self {
        Self::CorpoInvalido
    }
}

impl IntoResponse for ErroApi {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            Self::Aplicacao(erro) => descrever(erro),
            Self::CorpoInvalido => (
                StatusCode::BAD_REQUEST,
                "validation_error",
                "Corpo da requisição inválido.".to_string(),
            ),
            Self::OrigemProibida => (
                StatusCode::FORBIDDEN,
                "forbidden_origin",
                "Origem não permitida.".to_string(),
            ),
        };
        let corpo = CorpoErro {
            error: DetalheErro { code, message },
        };

        (status, Json(corpo)).into_response()
    }
}

fn descrever(erro: ErroAplicacao) -> (StatusCode, &'static str, String) {
    let mensagem = erro.to_string();
    let (status, codigo) = match erro {
        ErroAplicacao::Validacao(_) | ErroAplicacao::AceitePrivacidadeObrigatorio => {
            (StatusCode::BAD_REQUEST, "validation_error")
        }
        ErroAplicacao::EmailEmUso => (StatusCode::CONFLICT, "email_in_use"),
        ErroAplicacao::CredenciaisInvalidas => (StatusCode::UNAUTHORIZED, "invalid_credentials"),
        ErroAplicacao::LoginBloqueado => (StatusCode::TOO_MANY_REQUESTS, "login_blocked"),
        ErroAplicacao::NaoAutenticado => (StatusCode::UNAUTHORIZED, "unauthenticated"),
        ErroAplicacao::Inesperado(detalhe) => {
            tracing::error!(erro = %detalhe, "erro inesperado");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "Algo deu errado. Tente de novo.".to_string(),
            );
        }
    };

    (status, codigo, mensagem)
}
