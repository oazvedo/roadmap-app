use std::time::Duration;

use sqlx::PgPool;
use sqlx::migrate::MigrateError;
use sqlx::postgres::PgPoolOptions;

const MAXIMO_CONEXOES: u32 = 10;
const TEMPO_MAXIMO_PARA_CONECTAR: Duration = Duration::from_secs(2);

pub async fn aplicar_migrations(pool: &PgPool) -> Result<(), MigrateError> {
    sqlx::migrate!("../../migrations").run(pool).await
}

/// Cria o pool de conexões sem conectar na hora.
pub fn criar_pool(url_banco: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(MAXIMO_CONEXOES)
        .acquire_timeout(TEMPO_MAXIMO_PARA_CONECTAR)
        .connect_lazy(url_banco)
}
