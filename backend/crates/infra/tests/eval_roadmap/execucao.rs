use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use application::compartilhado::{ErroAplicacao, ErroRepositorio};
use application::ia::casos_de_uso::ObterChaveParaUso;
use application::ia::portas::{CifradorChave, RepositorioConfigsLlm};
use application::roadmaps::casos_de_uso::GerarRoadmap;
use application::roadmaps::portas::{Pausa, RegistroUsoLlm, RepositorioRoadmaps, UsoLlm};
use application::roadmaps::{DependenciasGerador, GeradorComTentativas};
use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::ia::{ChaveApi, ChaveCifrada, ConfigLlm, EntradaConfigLlm, ProvedorLlm};
use domain::roadmaps::Roadmap;
use infra::llm::{GeradorHttp, ModeloPadrao, prompt_roadmap};
use infra::relogio::RelogioSistema;
use serde_json::Value;
use time::OffsetDateTime;

use crate::caso::Caso;
use crate::juiz::{Avaliacao, avaliar, descrever_roadmap};

pub struct Resultado {
    pub caso: Caso,
    pub duracao: Duration,
    pub usos: Vec<UsoLlm>,
    pub geracao: Result<Avaliado, String>,
}

pub struct Avaliado {
    pub plano: Value,
    pub textos_proibidos_achados: Vec<String>,
    pub avaliacao: Result<Avaliacao, String>,
}

/// Faz o papel do banco para uma pessoa só; a chave fica em memória.
struct Ambiente {
    config: ConfigLlm,
    chave: String,
    usos: Mutex<Vec<UsoLlm>>,
}

fn cifrada_vazia() -> ChaveCifrada {
    ChaveCifrada {
        texto_cifrado: Vec::new(),
        iv: Vec::new(),
        tag: Vec::new(),
        dek_cifrada: Vec::new(),
        dek_iv: Vec::new(),
        dek_tag: Vec::new(),
        versao_kek: 1,
    }
}

#[async_trait]
impl RepositorioConfigsLlm for Ambiente {
    async fn salvar(&self, _: &ConfigLlm, _: &ChaveCifrada) -> Result<(), ErroRepositorio> {
        Ok(())
    }

    async fn buscar(&self, _: UsuarioId) -> Result<Option<ConfigLlm>, ErroRepositorio> {
        Ok(Some(self.config.clone()))
    }

    async fn buscar_com_chave(
        &self,
        _: UsuarioId,
    ) -> Result<Option<(ConfigLlm, ChaveCifrada)>, ErroRepositorio> {
        Ok(Some((self.config.clone(), cifrada_vazia())))
    }

    async fn apagar(&self, _: UsuarioId) -> Result<(), ErroRepositorio> {
        Ok(())
    }
}

impl CifradorChave for Ambiente {
    fn cifrar(&self, _: &ChaveApi, _: UsuarioId, _: ProvedorLlm) -> Result<ChaveCifrada, ErroAplicacao> {
        Ok(cifrada_vazia())
    }

    fn decifrar(&self, _: &ChaveCifrada, _: UsuarioId, _: ProvedorLlm) -> Result<ChaveApi, ErroAplicacao> {
        ChaveApi::new(&self.chave).map_err(ErroAplicacao::from)
    }
}

#[async_trait]
impl RepositorioRoadmaps for Ambiente {
    async fn salvar(&self, _: &Roadmap, _: Option<ChaveIdempotencia>) -> Result<(), ErroRepositorio> {
        Ok(())
    }
}

#[async_trait]
impl RegistroUsoLlm for Ambiente {
    async fn registrar(&self, uso: UsoLlm) {
        self.usos.lock().unwrap().push(uso);
    }

    fn registrar_em_segundo_plano(&self, uso: UsoLlm) {
        self.usos.lock().unwrap().push(uso);
    }
}

#[async_trait]
impl Pausa for Ambiente {
    async fn esperar(&self, duracao: Duration) {
        tokio::time::sleep(duracao).await;
    }
}

fn montar_caso_de_uso(ambiente: &Arc<Ambiente>, padrao: ModeloPadrao) -> GerarRoadmap {
    let gerador = GeradorComTentativas::new(DependenciasGerador {
        chaves: Arc::new(ObterChaveParaUso::new(ambiente.clone(), ambiente.clone())),
        configs: ambiente.clone(),
        gerador: Arc::new(GeradorHttp::new().com_padrao(ambiente.config.provedor(), padrao)),
        usos: ambiente.clone(),
        relogio: Arc::new(RelogioSistema),
        pausa: ambiente.clone(),
    });
    GerarRoadmap::new(
        Arc::new(gerador),
        ambiente.clone(),
        Arc::new(RelogioSistema),
        prompt_roadmap(),
    )
}

pub async fn executar_caso(
    caso: Caso,
    chave: &str,
    provedor: ProvedorLlm,
    padrao: ModeloPadrao,
) -> Resultado {
    let chave_api = ChaveApi::new(chave).unwrap();
    let usuario_id = UsuarioId::new();
    let agora = OffsetDateTime::now_utc();
    let entrada = EntradaConfigLlm {
        usuario_id,
        provedor,
        modelo: None,
        url_base: None,
    };
    let ambiente = Arc::new(Ambiente {
        config: ConfigLlm::nova(entrada, &chave_api, agora).unwrap(),
        chave: chave.to_string(),
        usos: Mutex::default(),
    });
    let gerar = montar_caso_de_uso(&ambiente, padrao);

    let inicio = Instant::now();
    let gerado = gerar
        .executar(caso.pedido.para_entrada(usuario_id, agora.date()))
        .await;
    let duracao = inicio.elapsed();
    let geracao = match gerado {
        Ok(roadmap) => Ok(conferir(&caso, &roadmap, provedor, &chave_api).await),
        Err(erro) => Err(erro.to_string()),
    };
    let usos = std::mem::take(&mut *ambiente.usos.lock().unwrap());
    Resultado {
        caso,
        duracao,
        usos,
        geracao,
    }
}

async fn conferir(caso: &Caso, roadmap: &Roadmap, provedor: ProvedorLlm, chave: &ChaveApi) -> Avaliado {
    let plano = descrever_roadmap(roadmap);
    let texto = plano.to_string().to_lowercase();
    let mut textos_proibidos_achados = Vec::new();
    for proibido in &caso.textos_proibidos {
        if texto.contains(&proibido.to_lowercase()) {
            textos_proibidos_achados.push(proibido.clone());
        }
    }
    Avaliado {
        plano,
        textos_proibidos_achados,
        avaliacao: avaliar(caso, roadmap, provedor, chave).await,
    }
}
