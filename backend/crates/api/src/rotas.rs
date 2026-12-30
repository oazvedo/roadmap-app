use axum::Router;
use axum::body::Body;
use axum::http::{HeaderName, HeaderValue, Method, Request, header};
use axum::middleware::from_fn_with_state;
use axum::routing::{delete, get, post, put};
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::{Level, Span};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use utoipa_swagger_ui::SwaggerUi;

use crate::documentacao::Documentacao;
use crate::endpoints::{autenticacao, bloqueios, ia, notas, roadmaps, saude};
use crate::estado_app::EstadoApp;
use crate::extratores::idempotencia::CABECALHO_IDEMPOTENCIA;
use crate::middlewares::autenticar::autenticar;
use crate::middlewares::conferir_origem::conferir_origem;

const CABECALHO_ID_REQUISICAO: &str = "x-request-id";
const CAMINHO_DO_SWAGGER: &str = "/swagger-ui";
const CAMINHO_DO_OPENAPI: &str = "/api-docs/openapi.json";

pub fn montar_rotas(estado: EstadoApp, origem_cors: HeaderValue) -> Router {
    let (rotas, _) = registrar_rotas(&estado).split_for_parts();

    aplicar_camadas(rotas, origem_cors.clone(), vec![origem_cors]).with_state(estado)
}

/// O Swagger chama a API a partir da própria origem dela, que o `conferir_origem` precisa aceitar.
pub fn montar_rotas_com_documentacao(estado: EstadoApp, origem_cors: HeaderValue, porta: u16) -> Router {
    let (rotas, documento) = registrar_rotas(&estado).split_for_parts();
    let swagger = SwaggerUi::new(CAMINHO_DO_SWAGGER).url(CAMINHO_DO_OPENAPI, documento);
    let mut origens = vec![origem_cors.clone()];
    for anfitriao in ["localhost", "127.0.0.1"] {
        if let Ok(origem) = HeaderValue::from_str(&format!("http://{anfitriao}:{porta}")) {
            origens.push(origem);
        }
    }

    aplicar_camadas(rotas.merge(swagger), origem_cors, origens).with_state(estado)
}

fn registrar_rotas(estado: &EstadoApp) -> OpenApiRouter<EstadoApp> {
    let rotas_autenticadas = OpenApiRouter::new()
        .routes(routes!(autenticacao::handlers::usuario_atual))
        .routes(routes!(
            ia::handlers::obter,
            ia::handlers::salvar,
            ia::handlers::remover
        ))
        .route(
            "/roadmaps",
            get(roadmaps::handlers::listar).post(roadmaps::handlers::gerar),
        )
        .route("/roadmaps/{id}", get(roadmaps::handlers::obter))
        .merge(rotas_da_trilha().into())
        .merge(rotas_do_diario().into())
        .route_layer(from_fn_with_state(estado.clone(), autenticar));

    OpenApiRouter::with_openapi(Documentacao::openapi())
        .routes(routes!(saude::handlers::verificar_saude))
        .routes(routes!(autenticacao::handlers::cadastrar))
        .routes(routes!(autenticacao::handlers::entrar))
        .routes(routes!(autenticacao::handlers::sair))
        .merge(rotas_autenticadas)
}

fn aplicar_camadas(
    rotas: Router<EstadoApp>,
    origem_cors: HeaderValue,
    origens_aceitas: Vec<HeaderValue>,
) -> Router<EstadoApp> {
    let camada_de_log = TraceLayer::new_for_http()
        .make_span_with(criar_span_da_requisicao)
        .on_response(DefaultOnResponse::new().level(Level::INFO));

    // Ordem importa: o id é criado antes do log da requisição e devolvido na resposta (RNF-18).
    let camadas_http = ServiceBuilder::new()
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(camada_de_log)
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(criar_camada_cors(origem_cors))
        .layer(from_fn_with_state(origens_aceitas, conferir_origem));

    rotas.layer(camadas_http)
}

fn rotas_da_trilha() -> Router<EstadoApp> {
    Router::new()
        .route("/roadmaps/{id}/phases/order", put(roadmaps::edicao::reordenar))
        .route("/roadmaps/{id}/phases/{fase_id}", put(roadmaps::edicao::editar))
        .route(
            "/roadmaps/{id}/phases/{fase_id}/manual",
            put(roadmaps::edicao::escrever),
        )
        .route(
            "/roadmaps/{id}/phases/{fase_id}/accept",
            post(roadmaps::fases::aceitar),
        )
        .route(
            "/roadmaps/{id}/phases/{fase_id}/reject",
            post(roadmaps::fases::rejeitar),
        )
        .route(
            "/roadmaps/{id}/phases/{fase_id}/regenerate",
            post(roadmaps::regeneracao::regenerar),
        )
        .route(
            "/roadmaps/{id}/phases/{fase_id}/complete",
            post(roadmaps::fases::concluir),
        )
        .route(
            "/roadmaps/{id}/tasks/{tarefa_id}/status",
            put(roadmaps::tarefas::mudar_status),
        )
}

fn rotas_do_diario() -> Router<EstadoApp> {
    Router::new()
        .route(
            "/notes",
            get(notas::handlers::listar).post(notas::handlers::criar),
        )
        .route(
            "/notes/{id}",
            put(notas::handlers::editar).delete(notas::handlers::excluir),
        )
        .route("/blockers", get(bloqueios::handlers::listar))
        .route("/blockers/analyses", post(bloqueios::handlers::analisar))
        .route("/blockers/summary", get(bloqueios::handlers::resumir))
        .route("/blockers/{id}/resolve", post(bloqueios::handlers::resolver))
        .route(
            "/blockers/{id}/tasks",
            post(bloqueios::handlers::adicionar_tarefa),
        )
        .route(
            "/blockers/{id}/tasks/{tarefa_id}",
            delete(bloqueios::handlers::desfazer_tarefa),
        )
}

fn criar_span_da_requisicao(requisicao: &Request<Body>) -> Span {
    let id_requisicao = ler_id_requisicao(requisicao);

    tracing::info_span!(
        "requisicao",
        request_id = %id_requisicao,
        metodo = %requisicao.method(),
        rota = %requisicao.uri().path(),
    )
}

fn ler_id_requisicao(requisicao: &Request<Body>) -> String {
    let Some(valor) = requisicao.headers().get(CABECALHO_ID_REQUISICAO) else {
        return String::from("ausente");
    };

    match valor.to_str() {
        Ok(texto) => texto.to_string(),
        Err(_) => String::from("invalido"),
    }
}

fn criar_camada_cors(origem: HeaderValue) -> CorsLayer {
    CorsLayer::new()
        .allow_origin(origem)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_credentials(true)
        .allow_headers([
            header::CONTENT_TYPE,
            HeaderName::from_static(CABECALHO_IDEMPOTENCIA),
        ])
}
