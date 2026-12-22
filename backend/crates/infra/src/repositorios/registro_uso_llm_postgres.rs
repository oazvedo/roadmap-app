use application::compartilhado::ErroRepositorio;
use application::roadmaps::portas::{RegistroUsoLlm, UsoLlm};
use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use super::erro::converter_erro;

#[derive(Clone)]
pub struct RegistroUsoLlmPostgres {
    pool: PgPool,
}

impl RegistroUsoLlmPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn gravar(&self, uso: &UsoLlm) -> Result<(), ErroRepositorio> {
        sqlx::query!(
            "INSERT INTO llm_usage_logs (
                id, user_id, feature, provider, model, prompt_version,
                input_tokens, output_tokens, latency_ms, status, created_at
             )
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
            Uuid::new_v4(),
            uso.usuario_id.para_uuid(),
            uso.funcionalidade,
            uso.provedor.como_texto(),
            uso.modelo,
            uso.versao_prompt,
            uso.tokens_entrada.map(limitar),
            uso.tokens_saida.map(limitar),
            limitar(uso.latencia_ms),
            uso.status,
            uso.criado_em,
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(())
    }
}

/// O provedor informa os tokens; um número absurdo não pode impedir o registro.
fn limitar(numero: u32) -> i32 {
    i32::try_from(numero).unwrap_or(i32::MAX)
}

#[async_trait]
impl RegistroUsoLlm for RegistroUsoLlmPostgres {
    async fn registrar(&self, uso: UsoLlm) {
        if let Err(erro) = self.gravar(&uso).await {
            tracing::error!(erro = %erro, status = uso.status, "uso de IA não registrado");
        }
    }

    fn registrar_em_segundo_plano(&self, uso: UsoLlm) {
        let registro = self.clone();
        tokio::spawn(async move { registro.registrar(uso).await });
    }
}
