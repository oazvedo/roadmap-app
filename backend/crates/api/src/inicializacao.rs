use std::net::SocketAddr;
use std::sync::Arc;

use application::saude::casos_de_uso::verificar_saude::VerificarSaude;
use application::saude::portas::VerificadorBanco;
use axum::http::HeaderValue;
use infra::banco;
use infra::configuracao::{Configuracao, ErroConfiguracao};
use infra::saude::VerificadorBancoPostgres;
use sqlx::PgPool;
use sqlx::migrate::MigrateError;
use tokio::net::TcpListener;

use crate::estado_app::EstadoApp;
use crate::rotas;

#[derive(Debug, thiserror::Error)]
pub enum ErroInicializacao {
    #[error(transparent)]
    Configuracao(#[from] ErroConfiguracao),
    #[error("DATABASE_URL inválida: {0}")]
    UrlBancoInvalida(#[from] sqlx::Error),
    #[error("falha ao aplicar as migrations: {0}")]
    Migrations(#[from] MigrateError),
    #[error("CORS_ALLOWED_ORIGIN inválida")]
    OrigemCorsInvalida,
    #[error("falha no servidor HTTP: {0}")]
    Servidor(#[from] std::io::Error),
}

pub async fn iniciar_servidor() -> Result<(), ErroInicializacao> {
    let configuracao = Configuracao::carregar()?;
    let pool = banco::criar_pool(&configuracao.url_banco)?;
    let origem_cors = converter_origem_cors(&configuracao.origem_cors_permitida)?;
    banco::aplicar_migrations(&pool).await?;

    let estado = montar_estado_app(pool);
    let app = rotas::montar_rotas(estado, origem_cors);

    let endereco = SocketAddr::from(([0, 0, 0, 0], configuracao.porta_api));
    let listener = TcpListener::bind(endereco).await?;
    tracing::info!(endereco = %endereco, "API iniciada");

    axum::serve(listener, app).await?;
    Ok(())
}

/// Único lugar que cria objetos concretos e liga as portas às implementações (docs/07 §4.5).
pub fn montar_estado_app(pool: PgPool) -> EstadoApp {
    let verificador_banco: Arc<dyn VerificadorBanco> = Arc::new(VerificadorBancoPostgres::new(pool));
    let verificar_saude = VerificarSaude::new(verificador_banco);

    EstadoApp {
        verificar_saude: Arc::new(verificar_saude),
    }
}

fn converter_origem_cors(origem: &str) -> Result<HeaderValue, ErroInicializacao> {
    match HeaderValue::from_str(origem) {
        Ok(valor) => Ok(valor),
        Err(_) => Err(ErroInicializacao::OrigemCorsInvalida),
    }
}
