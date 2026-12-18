use std::sync::Arc;

use domain::usuarios::{Email, Senha, Usuario};

use super::{AbrirSessao, SessaoAberta};
use crate::autenticacao::portas::{HasherSenha, RepositorioUsuarios};
use crate::compartilhado::{ErroAplicacao, ErroRepositorio, Relogio};

pub struct EntradaCadastrar {
    pub email: String,
    pub senha: String,
    pub aceitou_privacidade: bool,
}

pub struct Cadastrar {
    repositorio_usuarios: Arc<dyn RepositorioUsuarios>,
    hasher: Arc<dyn HasherSenha>,
    abrir_sessao: AbrirSessao,
    relogio: Arc<dyn Relogio>,
}

impl Cadastrar {
    pub fn new(
        repositorio_usuarios: Arc<dyn RepositorioUsuarios>,
        hasher: Arc<dyn HasherSenha>,
        abrir_sessao: AbrirSessao,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            repositorio_usuarios,
            hasher,
            abrir_sessao,
            relogio,
        }
    }

    pub async fn executar(&self, entrada: EntradaCadastrar) -> Result<SessaoAberta, ErroAplicacao> {
        if !entrada.aceitou_privacidade {
            return Err(ErroAplicacao::AceitePrivacidadeObrigatorio);
        }
        let email = Email::new(&entrada.email)?;
        let senha = Senha::new(entrada.senha)?;

        let existente = self.repositorio_usuarios.buscar_por_email(&email).await?;
        if existente.is_some() {
            return Err(ErroAplicacao::EmailEmUso);
        }

        let hash_senha = self.hasher.gerar(&senha).await?;
        let agora = self.relogio.agora();
        let usuario = Usuario::new(email, hash_senha, agora, agora);

        match self.repositorio_usuarios.salvar(&usuario).await {
            Ok(()) => self.abrir_sessao.executar(&usuario).await,
            Err(ErroRepositorio::Conflito) => Err(ErroAplicacao::EmailEmUso),
            Err(erro) => Err(erro.into()),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::autenticacao::fakes::{Banco, abridor};

    fn caso(banco: &Arc<Banco>) -> Cadastrar {
        Cadastrar::new(banco.clone(), banco.clone(), abridor(banco), banco.clone())
    }

    fn entrada(email: &str, aceitou_privacidade: bool) -> EntradaCadastrar {
        EntradaCadastrar {
            email: email.to_string(),
            senha: "senha-bem-longa".to_string(),
            aceitou_privacidade,
        }
    }

    #[tokio::test]
    async fn cadastro_cria_usuario_com_hash_e_sessao() {
        let banco = Arc::new(Banco::default());

        let aberta = caso(&banco).executar(entrada("ana@example.com", true)).await;

        assert_eq!(aberta.unwrap().email.como_texto(), "ana@example.com");
        let usuarios = banco.usuarios.lock().unwrap();
        assert_eq!(usuarios[0].hash_senha().expor(), "hash:senha-bem-longa");
        assert_eq!(banco.sessoes.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn ca_01_1_recusa_email_repetido() {
        let banco = Arc::new(Banco::default());
        let cadastrar = caso(&banco);
        cadastrar
            .executar(entrada("ana@example.com", true))
            .await
            .unwrap();

        let repetido = cadastrar.executar(entrada(" ANA@example.com", true)).await;

        assert_eq!(repetido.unwrap_err(), ErroAplicacao::EmailEmUso);
        assert_eq!(banco.usuarios.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn ca_01_7_sem_aceite_nao_cria_conta() {
        let banco = Arc::new(Banco::default());

        let recusado = caso(&banco).executar(entrada("ana@example.com", false)).await;

        assert_eq!(recusado.unwrap_err(), ErroAplicacao::AceitePrivacidadeObrigatorio);
        assert!(banco.usuarios.lock().unwrap().is_empty());
    }
}
