use application::compartilhado::{ErroAnalise, ErroAplicacao};
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use domain::roadmaps::ErroTrilha;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug)]
pub enum ErroApi {
    Aplicacao(ErroAplicacao),
    CorpoInvalido,
    OrigemProibida,
}

#[derive(Serialize, ToSchema)]
pub struct CorpoErro {
    error: DetalheErro,
}

#[derive(Serialize, ToSchema)]
pub struct DetalheErro {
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

const RECUSADO: StatusCode = StatusCode::UNPROCESSABLE_ENTITY;

fn descrever(erro: ErroAplicacao) -> (StatusCode, &'static str, String) {
    let mensagem = erro.to_string();
    let (status, codigo) = match erro {
        ErroAplicacao::Validacao(_)
        | ErroAplicacao::ValidacaoIa(_)
        | ErroAplicacao::PedidoRoadmap(_)
        | ErroAplicacao::Nota(_)
        | ErroAplicacao::ConteudoFase(_)
        | ErroAplicacao::ItemDeOutraFase
        | ErroAplicacao::InstrucaoLonga
        | ErroAplicacao::ModeloNaoInformado
        | ErroAplicacao::PaginacaoInvalida
        | ErroAplicacao::FiltroInvalido
        | ErroAplicacao::ChaveIdempotenciaInvalida
        | ErroAplicacao::AceitePrivacidadeObrigatorio => (StatusCode::BAD_REQUEST, "validation_error"),
        ErroAplicacao::TesteChaveFalhou(erro) | ErroAplicacao::FalhaIa(erro) => (RECUSADO, erro.codigo()),
        ErroAplicacao::GeracaoFalhou => (StatusCode::UNPROCESSABLE_ENTITY, "generation_failed"),
        ErroAplicacao::Analise(erro) => descrever_analise(erro),
        ErroAplicacao::ConfigIaNaoEncontrada => (StatusCode::NOT_FOUND, "ai_config_not_found"),
        ErroAplicacao::RoadmapNaoEncontrado => (StatusCode::NOT_FOUND, "roadmap_not_found"),
        ErroAplicacao::NotaNaoEncontrada => (StatusCode::NOT_FOUND, "note_not_found"),
        ErroAplicacao::SkillNaoEncontrada => (StatusCode::NOT_FOUND, "skill_not_found"),
        ErroAplicacao::BloqueioNaoEncontrado => (StatusCode::NOT_FOUND, "blocker_not_found"),
        ErroAplicacao::SugestaoNaoEncontrada => (StatusCode::NOT_FOUND, "suggestion_not_found"),
        ErroAplicacao::FaseCheia => (StatusCode::UNPROCESSABLE_ENTITY, "phase_full"),
        ErroAplicacao::SemFaseAtual => (StatusCode::UNPROCESSABLE_ENTITY, "no_current_phase"),
        ErroAplicacao::TarefaEmUso => (StatusCode::CONFLICT, "task_in_use"),
        ErroAplicacao::Trilha(erro) => descrever_trilha(erro),
        ErroAplicacao::FaseMudou => (StatusCode::CONFLICT, "phase_changed"),
        ErroAplicacao::OutroRoadmapAtivo => (StatusCode::CONFLICT, "active_roadmap_exists"),
        ErroAplicacao::RequisicaoEmAndamento => (StatusCode::CONFLICT, "request_in_progress"),
        ErroAplicacao::GeracaoEmAndamento => (StatusCode::CONFLICT, "generation_in_progress"),
        ErroAplicacao::ChaveIdempotenciaReutilizada => (RECUSADO, "idempotency_key_reused"),
        ErroAplicacao::IaNaoConfigurada => (StatusCode::CONFLICT, "ai_not_configured"),
        ErroAplicacao::EmailEmUso => (StatusCode::CONFLICT, "email_in_use"),
        ErroAplicacao::CredenciaisInvalidas => (StatusCode::UNAUTHORIZED, "invalid_credentials"),
        ErroAplicacao::LoginBloqueado => (StatusCode::TOO_MANY_REQUESTS, "login_blocked"),
        ErroAplicacao::NaoAutenticado => (StatusCode::UNAUTHORIZED, "unauthenticated"),
        ErroAplicacao::Inesperado(detalhe) => return descrever_inesperado(&detalhe),
    };

    (status, codigo, mensagem)
}

fn descrever_inesperado(detalhe: &str) -> (StatusCode, &'static str, String) {
    tracing::error!(erro = %detalhe, "erro inesperado");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "internal_error",
        "Algo deu errado. Tente de novo.".to_string(),
    )
}

fn descrever_analise(erro: ErroAnalise) -> (StatusCode, &'static str) {
    match erro {
        ErroAnalise::SemCondicoes(motivo) => (StatusCode::UNPROCESSABLE_ENTITY, motivo.codigo()),
        ErroAnalise::EmAndamento => (StatusCode::CONFLICT, "analysis_in_progress"),
        ErroAnalise::Falhou => (StatusCode::UNPROCESSABLE_ENTITY, "generation_failed"),
    }
}

fn descrever_trilha(erro: ErroTrilha) -> (StatusCode, &'static str) {
    match erro {
        ErroTrilha::FaseNaoEncontrada => (StatusCode::NOT_FOUND, "phase_not_found"),
        ErroTrilha::TarefaNaoEncontrada => (StatusCode::NOT_FOUND, "task_not_found"),
        ErroTrilha::FaseAnteriorNaoAceita => (StatusCode::CONFLICT, "previous_phase_not_accepted"),
        ErroTrilha::StatusNaoPermite => (StatusCode::CONFLICT, "invalid_phase_status"),
        ErroTrilha::TarefasObrigatoriasAbertas => (StatusCode::CONFLICT, "required_tasks_open"),
        ErroTrilha::OrdemInvalida => (StatusCode::BAD_REQUEST, "validation_error"),
        ErroTrilha::RoadmapEncerrado => (StatusCode::CONFLICT, "roadmap_closed"),
    }
}
