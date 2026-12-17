use std::process::ExitCode;

use tracing_subscriber::EnvFilter;

const NIVEL_DE_LOG_PADRAO: &str = "info";

#[tokio::main]
async fn main() -> ExitCode {
    // O .env é opcional: no CI e em produção as variáveis vêm do próprio ambiente.
    dotenvy::dotenv().ok();
    iniciar_logs();

    match api::inicializacao::iniciar_servidor().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            tracing::error!(erro = %erro, "falha ao iniciar a API");
            ExitCode::FAILURE
        }
    }
}

/// Logs em JSON (RNF-18). O nível vem do `RUST_LOG`.
fn iniciar_logs() {
    let filtro = match EnvFilter::try_from_default_env() {
        Ok(filtro) => filtro,
        Err(_) => EnvFilter::new(NIVEL_DE_LOG_PADRAO),
    };

    tracing_subscriber::fmt().json().with_env_filter(filtro).init();
}
