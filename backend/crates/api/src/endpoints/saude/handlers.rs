use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use crate::endpoints::saude::respostas::RespostaSaude;
use crate::estado_app::EstadoApp;

/// `GET /health`: 200 com o banco disponível, 503 sem ele (CA-M1.2 e CA-M1.3).
#[utoipa::path(
    get,
    path = "/health",
    tag = "saude",
    responses((status = 200, body = RespostaSaude), (status = 503, body = RespostaSaude))
)]
pub async fn verificar_saude(State(estado): State<EstadoApp>) -> (StatusCode, Json<RespostaSaude>) {
    let saida = estado.verificar_saude.executar().await;

    let status_http = if saida.banco_disponivel {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    let resposta = RespostaSaude::a_partir_de(&saida);

    (status_http, Json(resposta))
}
