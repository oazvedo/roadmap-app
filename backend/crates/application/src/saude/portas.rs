use async_trait::async_trait;

/// Verifica se o banco de dados responde. Implementada na `infra`.
#[async_trait]
pub trait VerificadorBanco: Send + Sync {
    async fn esta_disponivel(&self) -> bool;
}
