use application::compartilhado::ErroRepositorio;
use application::ia::portas::RepositorioConfigsLlm;
use async_trait::async_trait;
use domain::compartilhado::UsuarioId;
use domain::ia::{
    ChaveCifrada, ChaveMascarada, ConfigLlm, ConfigLlmId, DadosConfigLlm, ProvedorLlm, StatusConfigLlm,
    UrlBaseLlm,
};
use sqlx::{PgPool, Postgres, Transaction};
use time::OffsetDateTime;
use uuid::Uuid;

use super::erro::converter_erro;

pub struct RepositorioConfigsLlmPostgres {
    pool: PgPool,
}

impl RepositorioConfigsLlmPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

struct LinhaConfig {
    id: Uuid,
    user_id: Uuid,
    provider: String,
    model: Option<String>,
    base_url: Option<String>,
    masked_key: String,
    status: String,
    last_tested_at: Option<OffsetDateTime>,
    created_at: OffsetDateTime,
}

impl LinhaConfig {
    fn converter(self) -> Result<ConfigLlm, ErroRepositorio> {
        let provedor = ProvedorLlm::de_texto(&self.provider).map_err(dado_invalido)?;
        let status = StatusConfigLlm::de_texto(&self.status)
            .ok_or_else(|| ErroRepositorio::Falha(format!("status desconhecido: {}", self.status)))?;

        Ok(ConfigLlm::restaurar(DadosConfigLlm {
            id: ConfigLlmId::from(self.id),
            usuario_id: UsuarioId::from(self.user_id),
            provedor,
            modelo: self.model,
            url_base: self.base_url.map(UrlBaseLlm::restaurar),
            chave_mascarada: ChaveMascarada::restaurar(self.masked_key),
            status,
            testada_em: self.last_tested_at,
            criada_em: self.created_at,
        }))
    }
}

fn dado_invalido(erro: impl std::fmt::Display) -> ErroRepositorio {
    ErroRepositorio::Falha(format!("dado inválido no banco: {erro}"))
}

async fn gravar(pool: &PgPool, config: &ConfigLlm, chave: &ChaveCifrada) -> Result<(), ErroRepositorio> {
    let mut transacao = pool.begin().await.map_err(converter_erro)?;
    sqlx::query!(
        "DELETE FROM llm_provider_configs WHERE user_id = $1",
        config.usuario_id().para_uuid(),
    )
    .execute(&mut *transacao)
    .await
    .map_err(converter_erro)?;
    inserir(&mut transacao, config, chave).await?;
    transacao.commit().await.map_err(converter_erro)
}

async fn inserir(
    transacao: &mut Transaction<'_, Postgres>,
    config: &ConfigLlm,
    chave: &ChaveCifrada,
) -> Result<(), ErroRepositorio> {
    sqlx::query!(
        "INSERT INTO llm_provider_configs (
            id, user_id, provider, model, base_url,
            api_key_ciphertext, api_key_iv, api_key_auth_tag,
            encrypted_dek, dek_iv, dek_auth_tag, kek_version,
            masked_key, status, last_tested_at, created_at, updated_at
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $16)",
        config.id().para_uuid(),
        config.usuario_id().para_uuid(),
        config.provedor().como_texto(),
        config.modelo(),
        config.url_base().map(UrlBaseLlm::como_texto),
        chave.texto_cifrado,
        chave.iv,
        chave.tag,
        chave.dek_cifrada,
        chave.dek_iv,
        chave.dek_tag,
        chave.versao_kek,
        config.chave_mascarada().como_texto(),
        config.status().como_texto(),
        config.testada_em(),
        config.criada_em(),
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    Ok(())
}

#[async_trait]
impl RepositorioConfigsLlm for RepositorioConfigsLlmPostgres {
    async fn salvar(&self, config: &ConfigLlm, chave: &ChaveCifrada) -> Result<(), ErroRepositorio> {
        gravar(&self.pool, config, chave).await
    }

    async fn buscar(&self, usuario_id: UsuarioId) -> Result<Option<ConfigLlm>, ErroRepositorio> {
        let linha = sqlx::query_as!(
            LinhaConfig,
            "SELECT id, user_id, provider, model, base_url, masked_key, status, last_tested_at, created_at
             FROM llm_provider_configs
             WHERE user_id = $1 AND is_active = true",
            usuario_id.para_uuid(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(converter_erro)?;

        linha.map(LinhaConfig::converter).transpose()
    }

    async fn buscar_com_chave(
        &self,
        usuario_id: UsuarioId,
    ) -> Result<Option<(ConfigLlm, ChaveCifrada)>, ErroRepositorio> {
        let Some(config) = self.buscar(usuario_id).await? else {
            return Ok(None);
        };
        let material = sqlx::query!(
            "SELECT api_key_ciphertext, api_key_iv, api_key_auth_tag, encrypted_dek, dek_iv, dek_auth_tag, kek_version
             FROM llm_provider_configs
             WHERE user_id = $1 AND is_active = true",
            usuario_id.para_uuid(),
        )
        .fetch_one(&self.pool)
        .await
        .map_err(converter_erro)?;

        let chave = ChaveCifrada {
            texto_cifrado: material.api_key_ciphertext,
            iv: material.api_key_iv,
            tag: material.api_key_auth_tag,
            dek_cifrada: material.encrypted_dek,
            dek_iv: material.dek_iv,
            dek_tag: material.dek_auth_tag,
            versao_kek: material.kek_version,
        };
        Ok(Some((config, chave)))
    }

    async fn apagar(&self, usuario_id: UsuarioId) -> Result<(), ErroRepositorio> {
        sqlx::query!(
            "DELETE FROM llm_provider_configs WHERE user_id = $1",
            usuario_id.para_uuid(),
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(())
    }
}
