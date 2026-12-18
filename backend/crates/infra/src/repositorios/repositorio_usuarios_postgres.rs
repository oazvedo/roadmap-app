use application::autenticacao::portas::RepositorioUsuarios;
use application::compartilhado::ErroRepositorio;
use async_trait::async_trait;
use domain::compartilhado::UsuarioId;
use domain::usuarios::{DadosUsuario, Email, HashSenha, Usuario};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use super::erro::converter_erro;

pub struct RepositorioUsuariosPostgres {
    pool: PgPool,
}

impl RepositorioUsuariosPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

struct LinhaUsuario {
    id: Uuid,
    email: String,
    password_hash: String,
    consent_privacy_at: OffsetDateTime,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

#[async_trait]
impl RepositorioUsuarios for RepositorioUsuariosPostgres {
    async fn salvar(&self, usuario: &Usuario) -> Result<(), ErroRepositorio> {
        sqlx::query!(
            "INSERT INTO users
                (id, email, password_hash, consent_privacy_at, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6)",
            usuario.id().para_uuid(),
            usuario.email().como_texto(),
            usuario.hash_senha().expor(),
            usuario.aceite_privacidade_em(),
            usuario.criado_em(),
            usuario.atualizado_em(),
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(())
    }

    async fn buscar_por_email(&self, email: &Email) -> Result<Option<Usuario>, ErroRepositorio> {
        let linha = sqlx::query_as!(
            LinhaUsuario,
            "SELECT id, email, password_hash, consent_privacy_at, created_at, updated_at
             FROM users WHERE email = $1 AND deleted_at IS NULL",
            email.como_texto(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(converter_erro)?;
        linha.map(para_usuario).transpose()
    }

    async fn buscar_por_id(&self, id: UsuarioId) -> Result<Option<Usuario>, ErroRepositorio> {
        let linha = sqlx::query_as!(
            LinhaUsuario,
            "SELECT id, email, password_hash, consent_privacy_at, created_at, updated_at
             FROM users WHERE id = $1 AND deleted_at IS NULL",
            id.para_uuid(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(converter_erro)?;
        linha.map(para_usuario).transpose()
    }
}

fn para_usuario(linha: LinhaUsuario) -> Result<Usuario, ErroRepositorio> {
    let email = match Email::new(&linha.email) {
        Ok(email) => email,
        Err(erro) => return Err(ErroRepositorio::Falha(erro.to_string())),
    };
    Ok(Usuario::from(DadosUsuario {
        id: UsuarioId::from(linha.id),
        email,
        hash_senha: HashSenha::new(linha.password_hash),
        aceite_privacidade_em: linha.consent_privacy_at,
        criado_em: linha.created_at,
        atualizado_em: linha.updated_at,
    }))
}
