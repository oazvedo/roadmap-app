use std::sync::Mutex;

use async_trait::async_trait;
use domain::compartilhado::UsuarioId;
use domain::ia::{ChaveApi, ChaveCifrada, ConfigLlm, ProvedorLlm, UrlBaseLlm};
use time::{Duration, OffsetDateTime};

use super::ErroLlm;
use super::portas::*;
use crate::compartilhado::{ErroAplicacao, ErroRepositorio, Relogio};

pub const CHAVE_VALIDA: &str = "sk-ant-api03-FALSAabcdefghij7f3a";
pub const CHAVE_NOVA: &str = "sk-ant-api03-FALSAqrstuvwxyzabcb21c";

#[derive(Default)]
pub struct BancoIa {
    pub configs: Mutex<Vec<(ConfigLlm, ChaveCifrada)>>,
    pub resultado_teste: Mutex<Option<ErroLlm>>,
    pub testes: Mutex<Vec<String>>,
}

impl BancoIa {
    pub fn falhar_teste_com(&self, erro: ErroLlm) {
        *self.resultado_teste.lock().unwrap() = Some(erro);
    }

    pub fn quantidade_de_configs(&self) -> usize {
        self.configs.lock().unwrap().len()
    }
}

impl Relogio for BancoIa {
    fn agora(&self) -> OffsetDateTime {
        OffsetDateTime::UNIX_EPOCH + Duration::days(1)
    }
}

#[async_trait]
impl RepositorioConfigsLlm for BancoIa {
    async fn salvar(&self, config: &ConfigLlm, chave: &ChaveCifrada) -> Result<(), ErroRepositorio> {
        let mut configs = self.configs.lock().unwrap();
        configs.retain(|(existente, _)| existente.usuario_id() != config.usuario_id());
        configs.push((config.clone(), chave.clone()));
        Ok(())
    }

    async fn buscar(&self, usuario_id: UsuarioId) -> Result<Option<ConfigLlm>, ErroRepositorio> {
        Ok(self.buscar_com_chave(usuario_id).await?.map(|(config, _)| config))
    }

    async fn buscar_com_chave(
        &self,
        usuario_id: UsuarioId,
    ) -> Result<Option<(ConfigLlm, ChaveCifrada)>, ErroRepositorio> {
        let configs = self.configs.lock().unwrap();
        Ok(configs
            .iter()
            .find(|(config, _)| config.usuario_id() == usuario_id)
            .cloned())
    }

    async fn apagar(&self, usuario_id: UsuarioId) -> Result<(), ErroRepositorio> {
        self.configs
            .lock()
            .unwrap()
            .retain(|(config, _)| config.usuario_id() != usuario_id);
        Ok(())
    }
}

/// Cifra invertendo os bytes: o suficiente para provar que o texto puro não chega ao repositório.
impl CifradorChave for BancoIa {
    fn cifrar(
        &self,
        chave: &ChaveApi,
        _usuario_id: UsuarioId,
        _provedor: ProvedorLlm,
    ) -> Result<ChaveCifrada, ErroAplicacao> {
        let mut bytes = chave.expor().as_bytes().to_vec();
        bytes.reverse();
        Ok(ChaveCifrada {
            texto_cifrado: bytes,
            iv: vec![0; 12],
            tag: vec![0; 16],
            dek_cifrada: vec![0; 48],
            dek_iv: vec![0; 12],
            dek_tag: vec![0; 16],
            versao_kek: 1,
        })
    }

    fn decifrar(
        &self,
        cifrada: &ChaveCifrada,
        _usuario_id: UsuarioId,
        _provedor: ProvedorLlm,
    ) -> Result<ChaveApi, ErroAplicacao> {
        let mut bytes = cifrada.texto_cifrado.clone();
        bytes.reverse();
        let texto = String::from_utf8(bytes).map_err(|erro| ErroAplicacao::Inesperado(erro.to_string()))?;
        ChaveApi::new(&texto).map_err(ErroAplicacao::from)
    }
}

#[async_trait]
impl TestadorChaveLlm for BancoIa {
    async fn testar(
        &self,
        provedor: ProvedorLlm,
        _url_base: Option<&UrlBaseLlm>,
        _chave: &ChaveApi,
    ) -> Result<(), ErroLlm> {
        self.testes
            .lock()
            .unwrap()
            .push(provedor.como_texto().to_string());
        match *self.resultado_teste.lock().unwrap() {
            Some(erro) => Err(erro),
            None => Ok(()),
        }
    }
}
