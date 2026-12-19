use application::compartilhado::ErroAplicacao;
use application::ia::ErroLlm;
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
    #[serde(rename = "canSaveAnyway", skip_serializing_if = "std::ops::Not::not")]
    pode_salvar_mesmo_assim: bool,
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
        let pode_salvar_mesmo_assim = matches!(
            &self,
            Self::Aplicacao(ErroAplicacao::TesteChaveFalhou(erro)) if erro.permite_salvar_mesmo_assim()
        );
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
            error: DetalheErro {
                code,
                message,
                pode_salvar_mesmo_assim,
            },
        };

        (status, Json(corpo)).into_response()
    }
}

fn descrever(erro: ErroAplicacao) -> (StatusCode, &'static str, String) {
    let mensagem = erro.to_string();
    let (status, codigo) = match erro {
        ErroAplicacao::Validacao(_)
        | ErroAplicacao::ValidacaoIa(_)
        | ErroAplicacao::AceitePrivacidadeObrigatorio => (StatusCode::BAD_REQUEST, "validation_error"),
        ErroAplicacao::TesteChaveFalhou(erro) => (StatusCode::UNPROCESSABLE_ENTITY, codigo_do_teste(erro)),
        ErroAplicacao::ConfigIaNaoEncontrada => (StatusCode::NOT_FOUND, "ai_config_not_found"),
        ErroAplicacao::IaNaoConfigurada => (StatusCode::CONFLICT, "ai_not_configured"),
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

fn codigo_do_teste(erro: ErroLlm) -> &'static str {
    match erro {
        ErroLlm::ChaveInvalida => "invalid_key",
        ErroLlm::LimiteRequisicoes => "rate_limited",
        ErroLlm::CotaEsgotada => "quota_exceeded",
        ErroLlm::Timeout => "timeout",
        ErroLlm::ProvedorIndisponivel => "provider_unavailable",
        ErroLlm::DestinoNaoPermitido => "invalid_base_url",
    }
}
