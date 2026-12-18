use std::sync::Arc;

use domain::usuarios::{Email, Senha};

use super::{AbrirSessao, SessaoAberta};
use crate::autenticacao::portas::{HasherSenha, RepositorioBloqueiosLogin, RepositorioUsuarios};
use crate::compartilhado::{ErroAplicacao, Relogio};

pub struct EntradaEntrar {
    pub email: String,
    pub senha: String,
}

pub struct Entrar {
    repositorio_usuarios: Arc<dyn RepositorioUsuarios>,
    repositorio_bloqueios: Arc<dyn RepositorioBloqueiosLogin>,
    hasher: Arc<dyn HasherSenha>,
    abrir_sessao: AbrirSessao,
    relogio: Arc<dyn Relogio>,
}

impl Entrar {
    pub fn new(
        repositorio_usuarios: Arc<dyn RepositorioUsuarios>,
        repositorio_bloqueios: Arc<dyn RepositorioBloqueiosLogin>,
        hasher: Arc<dyn HasherSenha>,
        abrir_sessao: AbrirSessao,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            repositorio_usuarios,
            repositorio_bloqueios,
            hasher,
            abrir_sessao,
            relogio,
        }
    }

    pub async fn executar(&self, entrada: EntradaEntrar) -> Result<SessaoAberta, ErroAplicacao> {
        let email = Email::new(&entrada.email)?;
        let agora = self.relogio.agora();
        let liberada = self
            .repositorio_bloqueios
            .registrar_tentativa(&email, agora)
            .await?;
        if !liberada {
            return Err(ErroAplicacao::LoginBloqueado);
        }

        let Ok(senha) = Senha::new(entrada.senha) else {
            return Err(ErroAplicacao::CredenciaisInvalidas);
        };
        let Some(usuario) = self.repositorio_usuarios.buscar_por_email(&email).await? else {
            let hash_ficticio = self.hasher.hash_ficticio();
            self.hasher.conferir(&senha, &hash_ficticio).await?;
            return Err(ErroAplicacao::CredenciaisInvalidas);
        };
        if !self.hasher.conferir(&senha, usuario.hash_senha()).await? {
            return Err(ErroAplicacao::CredenciaisInvalidas);
        }

        self.repositorio_bloqueios.apagar(&email).await?;
        self.abrir_sessao.executar(&usuario).await
    }
}

#[cfg(test)]
mod testes {
    use time::Duration;

    use super::*;
    use crate::autenticacao::casos_de_uso::{Cadastrar, EntradaCadastrar};
    use crate::autenticacao::fakes::{Banco, abridor};

    const SENHA: &str = "senha-bem-longa";

    async fn preparar() -> (Arc<Banco>, Entrar) {
        let banco = Arc::new(Banco::default());
        let cadastrar = Cadastrar::new(banco.clone(), banco.clone(), abridor(&banco), banco.clone());
        let entrada = EntradaCadastrar {
            email: "ana@example.com".to_string(),
            senha: SENHA.to_string(),
            aceitou_privacidade: true,
        };
        cadastrar.executar(entrada).await.unwrap();

        let entrar = Entrar::new(
            banco.clone(),
            banco.clone(),
            banco.clone(),
            abridor(&banco),
            banco.clone(),
        );
        (banco, entrar)
    }

    fn entrada(email: &str, senha: &str) -> EntradaEntrar {
        EntradaEntrar {
            email: email.to_string(),
            senha: senha.to_string(),
        }
    }

    #[tokio::test]
    async fn senha_certa_abre_sessao_e_zera_as_falhas() {
        let (banco, entrar) = preparar().await;

        let aberta = entrar.executar(entrada("ana@example.com", SENHA)).await;

        assert!(aberta.is_ok());
        assert!(banco.bloqueios.lock().unwrap().is_empty());
        assert_eq!(banco.sessoes.lock().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn ca_01_5_email_inexistente_e_senha_errada_sao_iguais() {
        let (banco, entrar) = preparar().await;

        for (email, senha) in [("ana@example.com", "senha-errada"), ("bia@example.com", SENHA)] {
            let recusado = entrar.executar(entrada(email, senha)).await;
            assert_eq!(recusado.unwrap_err(), ErroAplicacao::CredenciaisInvalidas);
        }
        assert_eq!(*banco.conferencias.lock().unwrap(), 2);

        let curta = entrar.executar(entrada("ana@example.com", "curta")).await;
        assert_eq!(curta.unwrap_err(), ErroAplicacao::CredenciaisInvalidas);
    }

    #[tokio::test]
    async fn ca_01_4_sexta_tentativa_e_recusada_mesmo_com_senha_certa() {
        let (banco, entrar) = preparar().await;
        for _ in 0..5 {
            let errada = entrar.executar(entrada("ana@example.com", "senha-errada")).await;
            assert_eq!(errada.unwrap_err(), ErroAplicacao::CredenciaisInvalidas);
        }

        let sexta = entrar.executar(entrada("ana@example.com", SENHA)).await;
        assert_eq!(sexta.unwrap_err(), ErroAplicacao::LoginBloqueado);
        assert_eq!(*banco.conferencias.lock().unwrap(), 5);

        banco.avancar(Duration::minutes(15));
        assert!(entrar.executar(entrada("ana@example.com", SENHA)).await.is_ok());
    }
}
