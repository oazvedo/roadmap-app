use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use domain::compartilhado::{SessaoId, UsuarioId};
use domain::sessoes::{HashTokenSessao, PoliticaSessao, Sessao, TokenSessao};
use domain::usuarios::{BloqueioLogin, Email, HashSenha, Senha, Usuario};
use time::{Duration, OffsetDateTime};

use super::casos_de_uso::AbrirSessao;
use super::portas::*;
use crate::compartilhado::{ErroAplicacao, ErroRepositorio, Relogio};

#[derive(Default)]
pub struct Banco {
    pub usuarios: Mutex<Vec<Usuario>>,
    pub sessoes: Mutex<Vec<Sessao>>,
    pub bloqueios: Mutex<Vec<(Email, BloqueioLogin)>>,
    pub conferencias: Mutex<u32>,
    pub tokens: Mutex<u8>,
    pub avanco: Mutex<Duration>,
}

impl Banco {
    pub fn avancar(&self, tempo: Duration) {
        *self.avanco.lock().unwrap() += tempo;
    }
}

pub fn politica() -> PoliticaSessao {
    PoliticaSessao::new(Duration::hours(24), Duration::days(30))
}

pub fn abridor(banco: &Arc<Banco>) -> AbrirSessao {
    AbrirSessao::new(banco.clone(), banco.clone(), politica(), banco.clone())
}

impl Relogio for Banco {
    fn agora(&self) -> OffsetDateTime {
        OffsetDateTime::UNIX_EPOCH + *self.avanco.lock().unwrap()
    }
}

#[async_trait]
impl RepositorioUsuarios for Banco {
    async fn salvar(&self, usuario: &Usuario) -> Result<(), ErroRepositorio> {
        self.usuarios.lock().unwrap().push(usuario.clone());
        Ok(())
    }

    async fn buscar_por_email(&self, email: &Email) -> Result<Option<Usuario>, ErroRepositorio> {
        let usuarios = self.usuarios.lock().unwrap();
        Ok(usuarios.iter().find(|u| u.email() == email).cloned())
    }

    async fn buscar_por_id(&self, id: UsuarioId) -> Result<Option<Usuario>, ErroRepositorio> {
        let usuarios = self.usuarios.lock().unwrap();
        Ok(usuarios.iter().find(|u| u.id() == id).cloned())
    }
}

#[async_trait]
impl RepositorioSessoes for Banco {
    async fn salvar(&self, sessao: &Sessao) -> Result<(), ErroRepositorio> {
        self.sessoes.lock().unwrap().push(sessao.clone());
        Ok(())
    }

    async fn buscar_por_hash(&self, hash: HashTokenSessao) -> Result<Option<Sessao>, ErroRepositorio> {
        let sessoes = self.sessoes.lock().unwrap();
        Ok(sessoes.iter().find(|s| s.hash_token() == hash).cloned())
    }

    async fn atualizar_validade(&self, sessao: &Sessao) -> Result<(), ErroRepositorio> {
        let mut sessoes = self.sessoes.lock().unwrap();
        for salva in sessoes.iter_mut() {
            if salva.id() == sessao.id() {
                *salva = sessao.clone();
            }
        }
        Ok(())
    }

    async fn apagar(&self, id: SessaoId, usuario_id: UsuarioId) -> Result<(), ErroRepositorio> {
        let mut sessoes = self.sessoes.lock().unwrap();
        sessoes.retain(|s| s.id() != id || s.usuario_id() != usuario_id);
        Ok(())
    }

    async fn apagar_vencidas(
        &self,
        usuario_id: UsuarioId,
        agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio> {
        let mut sessoes = self.sessoes.lock().unwrap();
        sessoes.retain(|s| s.usuario_id() != usuario_id || s.esta_valida(agora));
        Ok(())
    }
}

#[async_trait]
impl RepositorioBloqueiosLogin for Banco {
    async fn registrar_tentativa(
        &self,
        email: &Email,
        agora: OffsetDateTime,
    ) -> Result<bool, ErroRepositorio> {
        let mut bloqueios = self.bloqueios.lock().unwrap();
        if !bloqueios.iter().any(|(dono, _)| dono == email) {
            bloqueios.push((email.clone(), BloqueioLogin::new(agora)));
        }
        for (dono, bloqueio) in bloqueios.iter_mut() {
            if dono == email {
                let liberada = !bloqueio.esta_bloqueado(agora);
                bloqueio.registrar_falha(agora);
                return Ok(liberada);
            }
        }
        Ok(true)
    }

    async fn apagar(&self, email: &Email) -> Result<(), ErroRepositorio> {
        self.bloqueios.lock().unwrap().retain(|(dono, _)| dono != email);
        Ok(())
    }
}

#[async_trait]
impl HasherSenha for Banco {
    async fn gerar(&self, senha: &Senha) -> Result<HashSenha, ErroAplicacao> {
        Ok(HashSenha::new(format!("hash:{}", senha.expor())))
    }

    async fn conferir(&self, senha: &Senha, hash: &HashSenha) -> Result<bool, ErroAplicacao> {
        *self.conferencias.lock().unwrap() += 1;
        Ok(hash.expor() == format!("hash:{}", senha.expor()))
    }

    fn hash_ficticio(&self) -> HashSenha {
        HashSenha::new("ficticio".to_string())
    }
}

impl GeradorTokenSessao for Banco {
    fn gerar(&self) -> Result<TokenSessao, ErroAplicacao> {
        let mut tokens = self.tokens.lock().unwrap();
        *tokens += 1;
        Ok(TokenSessao::new(tokens.to_string()))
    }

    fn calcular_hash(&self, token: &TokenSessao) -> HashTokenSessao {
        let mut bytes = [0; 32];
        for (destino, origem) in bytes.iter_mut().zip(token.expor().bytes()) {
            *destino = origem;
        }
        HashTokenSessao::new(bytes)
    }
}
