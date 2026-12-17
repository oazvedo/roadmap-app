use application::saude::portas::VerificadorBanco;
use async_trait::async_trait;
use sqlx::PgPool;

pub struct VerificadorBancoPostgres {
    pool: PgPool,
}

impl VerificadorBancoPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl VerificadorBanco for VerificadorBancoPostgres {
    async fn esta_disponivel(&self) -> bool {
        let resultado = sqlx::query("SELECT 1").execute(&self.pool).await;
        match resultado {
            Ok(_) => true,
            Err(erro) => {
                tracing::warn!(erro = %erro, "banco de dados indisponível");
                false
            }
        }
    }
}
