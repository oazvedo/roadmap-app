use application::autenticacao::portas::RepositorioBloqueiosLogin;
use application::compartilhado::ErroRepositorio;
use async_trait::async_trait;
use domain::usuarios::{BloqueioLogin, Email};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use time::OffsetDateTime;

use super::erro::converter_erro;

pub struct RepositorioBloqueiosLoginPostgres {
    pool: PgPool,
}

impl RepositorioBloqueiosLoginPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RepositorioBloqueiosLogin for RepositorioBloqueiosLoginPostgres {
    async fn registrar_tentativa(
        &self,
        email: &Email,
        agora: OffsetDateTime,
    ) -> Result<bool, ErroRepositorio> {
        let hash_email = calcular_hash(email);
        let mut transacao = self.pool.begin().await.map_err(converter_erro)?;

        // O DO UPDATE sem mudança trava a linha até o commit, mesmo quando ela já existe.
        let linha = sqlx::query!(
            "INSERT INTO login_throttles (email_hash, failure_count, window_started_at)
             VALUES ($1, 0, $2)
             ON CONFLICT (email_hash) DO UPDATE SET email_hash = EXCLUDED.email_hash
             RETURNING failure_count, window_started_at, blocked_until",
            &hash_email,
            agora,
        )
        .fetch_one(&mut *transacao)
        .await
        .map_err(converter_erro)?;

        let falhas = u8::try_from(linha.failure_count).unwrap_or(u8::MAX);
        let mut bloqueio = BloqueioLogin::restaurar(falhas, linha.window_started_at, linha.blocked_until);
        let liberada = !bloqueio.esta_bloqueado(agora);
        bloqueio.registrar_falha(agora);

        sqlx::query!(
            "UPDATE login_throttles
             SET failure_count = $2, window_started_at = $3, blocked_until = $4
             WHERE email_hash = $1",
            &hash_email,
            i16::from(bloqueio.falhas()),
            bloqueio.janela_iniciada_em(),
            bloqueio.bloqueado_ate(),
        )
        .execute(&mut *transacao)
        .await
        .map_err(converter_erro)?;

        transacao.commit().await.map_err(converter_erro)?;
        Ok(liberada)
    }

    async fn apagar(&self, email: &Email) -> Result<(), ErroRepositorio> {
        sqlx::query!(
            "DELETE FROM login_throttles WHERE email_hash = $1",
            &calcular_hash(email),
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(())
    }
}

fn calcular_hash(email: &Email) -> Vec<u8> {
    Sha256::digest(email.como_texto()).to_vec()
}
