use time::OffsetDateTime;

use super::{Email, HashSenha};
use crate::compartilhado::UsuarioId;

pub struct DadosUsuario {
    pub id: UsuarioId,
    pub email: Email,
    pub hash_senha: HashSenha,
    pub aceite_privacidade_em: OffsetDateTime,
    pub criado_em: OffsetDateTime,
    pub atualizado_em: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct Usuario {
    id: UsuarioId,
    email: Email,
    hash_senha: HashSenha,
    aceite_privacidade_em: OffsetDateTime,
    criado_em: OffsetDateTime,
    atualizado_em: OffsetDateTime,
}

impl Usuario {
    pub fn new(
        email: Email,
        hash_senha: HashSenha,
        aceite_privacidade_em: OffsetDateTime,
        agora: OffsetDateTime,
    ) -> Self {
        Self {
            id: UsuarioId::new(),
            email,
            hash_senha,
            aceite_privacidade_em,
            criado_em: agora,
            atualizado_em: agora,
        }
    }

    pub fn id(&self) -> UsuarioId {
        self.id
    }

    pub fn email(&self) -> &Email {
        &self.email
    }

    pub fn hash_senha(&self) -> &HashSenha {
        &self.hash_senha
    }

    pub fn aceite_privacidade_em(&self) -> OffsetDateTime {
        self.aceite_privacidade_em
    }

    pub fn criado_em(&self) -> OffsetDateTime {
        self.criado_em
    }

    pub fn atualizado_em(&self) -> OffsetDateTime {
        self.atualizado_em
    }
}

impl From<DadosUsuario> for Usuario {
    fn from(dados: DadosUsuario) -> Self {
        Self {
            id: dados.id,
            email: dados.email,
            hash_senha: dados.hash_senha,
            aceite_privacidade_em: dados.aceite_privacidade_em,
            criado_em: dados.criado_em,
            atualizado_em: dados.atualizado_em,
        }
    }
}
