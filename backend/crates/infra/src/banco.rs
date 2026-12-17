use std::time::Duration;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

const MAXIMO_CONEXOES: u32 = 10;
const TEMPO_MAXIMO_PARA_CONECTAR: Duration = Duration::from_secs(2);

/// Cria o pool de conexões sem conectar na hora.
/// Assim a API sobe mesmo com o banco fora do ar e o `/health` consegue responder 503.
pub fn criar_pool(url_banco: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(MAXIMO_CONEXOES)
        .acquire_timeout(TEMPO_MAXIMO_PARA_CONECTAR)
        .connect_lazy(url_banco)
}
