use application::autenticacao::portas::HasherSenha;
use application::compartilhado::ErroAplicacao;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{Error, PasswordHasher, PasswordVerifier};
use argon2::{Algorithm, Argon2, Params, Version};
use async_trait::async_trait;
use domain::usuarios::{HashSenha, Senha};
use tokio::task;

const MEMORIA_KIB: u32 = 19 * 1024;
const ITERACOES: u32 = 2;
const PARALELISMO: u32 = 1;

pub struct HasherSenhaArgon2 {
    argon2: Argon2<'static>,
    hash_ficticio: HashSenha,
}

impl HasherSenhaArgon2 {
    pub fn new() -> Result<Self, ErroAplicacao> {
        Self::com_parametros(MEMORIA_KIB, ITERACOES, PARALELISMO)
    }

    fn com_parametros(memoria_kib: u32, iteracoes: u32, paralelismo: u32) -> Result<Self, ErroAplicacao> {
        let parametros = match Params::new(memoria_kib, iteracoes, paralelismo, None) {
            Ok(parametros) => parametros,
            Err(erro) => return Err(ErroAplicacao::Inesperado(erro.to_string())),
        };
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, parametros);
        let hash_ficticio = calcular(&argon2, "senha-que-ninguem-usa")?;

        Ok(Self {
            argon2,
            hash_ficticio,
        })
    }
}

#[async_trait]
impl HasherSenha for HasherSenhaArgon2 {
    async fn gerar(&self, senha: &Senha) -> Result<HashSenha, ErroAplicacao> {
        let argon2 = self.argon2.clone();
        let texto = senha.expor().to_string();
        task::spawn_blocking(move || calcular(&argon2, &texto))
            .await
            .map_err(falha_na_tarefa)?
    }

    async fn conferir(&self, senha: &Senha, hash: &HashSenha) -> Result<bool, ErroAplicacao> {
        let argon2 = self.argon2.clone();
        let texto = senha.expor().to_string();
        let hash = hash.clone();
        task::spawn_blocking(move || comparar(&argon2, &texto, &hash))
            .await
            .map_err(falha_na_tarefa)?
    }

    fn hash_ficticio(&self) -> HashSenha {
        self.hash_ficticio.clone()
    }
}

fn calcular(argon2: &Argon2<'static>, senha: &str) -> Result<HashSenha, ErroAplicacao> {
    match argon2.hash_password(senha.as_bytes()) {
        Ok(hash) => Ok(HashSenha::new(hash.to_string())),
        Err(erro) => Err(ErroAplicacao::Inesperado(erro.to_string())),
    }
}

fn comparar(argon2: &Argon2<'static>, senha: &str, hash: &HashSenha) -> Result<bool, ErroAplicacao> {
    let esperado = match PasswordHash::new(hash.expor()) {
        Ok(esperado) => esperado,
        Err(erro) => return Err(ErroAplicacao::Inesperado(erro.to_string())),
    };
    match argon2.verify_password(senha.as_bytes(), &esperado) {
        Ok(()) => Ok(true),
        Err(Error::PasswordInvalid) => Ok(false),
        Err(erro) => Err(ErroAplicacao::Inesperado(erro.to_string())),
    }
}

fn falha_na_tarefa(erro: task::JoinError) -> ErroAplicacao {
    ErroAplicacao::Inesperado(erro.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn senha(texto: &str) -> Senha {
        Senha::new(texto.to_string()).unwrap()
    }

    #[tokio::test]
    async fn ca_01_2_gera_hash_argon2id_e_confere() {
        let hasher = HasherSenhaArgon2::com_parametros(8, 1, 1).unwrap();

        let hash = hasher.gerar(&senha("senha-bem-longa")).await.unwrap();

        assert!(hash.expor().starts_with("$argon2id$"));
        assert!(!hash.expor().contains("senha-bem-longa"));
        assert!(hasher.conferir(&senha("senha-bem-longa"), &hash).await.unwrap());
        assert!(!hasher.conferir(&senha("outra-senha-longa"), &hash).await.unwrap());
    }

    #[test]
    fn producao_usa_os_parametros_do_adr_0006() {
        let hash = HasherSenhaArgon2::new().unwrap().hash_ficticio();

        assert!(hash.expor().contains("m=19456,t=2,p=1"));
    }
}
