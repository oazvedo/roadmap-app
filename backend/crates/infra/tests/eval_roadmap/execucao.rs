use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use application::compartilhado::{ErroAplicacao, ErroRepositorio};
use application::ia::casos_de_uso::ObterChaveParaUso;
use application::ia::portas::{CifradorChave, RepositorioConfigsLlm};
use application::roadmaps::casos_de_uso::{GerarFase, GerarRoadmap, PedidoFase};
use application::roadmaps::portas::{Pausa, RegistroUsoLlm, RepositorioRoadmaps, UsoLlm};
use application::roadmaps::{DependenciasGerador, GeradorComTentativas};
use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::ia::{ChaveApi, ChaveCifrada, ConfigLlm, EntradaConfigLlm, ProvedorLlm};
use domain::roadmaps::{FaseId, Roadmap};
use infra::llm::{GeradorHttp, ModeloPadrao, prompt_fase, prompt_roadmap};
use infra::relogio::RelogioSistema;
use serde_json::{Value, json};
use time::OffsetDateTime;

use crate::caso::Caso;
use crate::juiz::{Avaliacao, JUIZ_DA_FASE, JUIZ_DO_ROADMAP, avaliar, descrever_fase, descrever_roadmap};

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
pub struct Ambiente {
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

pub fn montar_gerador(ambiente: &Arc<Ambiente>, padrao: ModeloPadrao) -> Arc<GeradorComTentativas> {
    Arc::new(GeradorComTentativas::new(DependenciasGerador {
        chaves: Arc::new(ObterChaveParaUso::new(ambiente.clone(), ambiente.clone())),
        configs: ambiente.clone(),
        gerador: Arc::new(GeradorHttp::new().com_padrao(ambiente.config.provedor(), padrao)),
        usos: ambiente.clone(),
        relogio: Arc::new(RelogioSistema),
        pausa: ambiente.clone(),
    }))
}

/// O plano gerado e o que o juiz lê sobre ele.
struct Gerado {
    plano: Value,
    instrucoes_do_juiz: &'static str,
    mensagem_ao_juiz: Value,
}

async fn gerar(
    caso: &Caso,
    ambiente: &Arc<Ambiente>,
    gerador: Arc<GeradorComTentativas>,
) -> Result<Gerado, ErroAplicacao> {
    let usuario_id = ambiente.config.usuario_id();
    let hoje = OffsetDateTime::now_utc().date();
    let relogio = Arc::new(RelogioSistema);
    let Some(fase) = &caso.fase else {
        let gerar = GerarRoadmap::new(gerador, ambiente.clone(), relogio, prompt_roadmap());
        let roadmap = gerar.executar(caso.pedido.para_entrada(usuario_id, hoje)).await?;
        let plano = descrever_roadmap(&roadmap);
        return Ok(Gerado {
            mensagem_ao_juiz: json!({ "request": caso.pedido, "roadmap": plano }),
            instrucoes_do_juiz: JUIZ_DO_ROADMAP,
            plano,
        });
    };

    let roadmap = caso.roadmap_existente(fase, hoje);
    let pedido = PedidoFase {
        usuario_id,
        roadmap: &roadmap,
        fase_id: FaseId::from(roadmap.fases[fase.posicao - 1].id),
        instrucao: fase.instrucao.as_deref(),
    };
    let nova = GerarFase::new(gerador, relogio, prompt_fase())
        .executar(pedido)
        .await?;
    let plano = descrever_fase(nova.conteudo());
    Ok(Gerado {
        mensagem_ao_juiz: json!({
            "request": caso.pedido,
            "phases": fase.descrever_fases(),
            "position": fase.posicao,
            "instruction": fase.instrucao,
            "newPhase": plano,
        }),
        instrucoes_do_juiz: JUIZ_DA_FASE,
        plano,
    })
}

pub fn montar_ambiente(chave: &str, provedor: ProvedorLlm) -> Arc<Ambiente> {
    let chave_api = ChaveApi::new(chave).unwrap();
    let entrada = EntradaConfigLlm {
        usuario_id: UsuarioId::new(),
        provedor,
        modelo: None,
        url_base: None,
    };
    Arc::new(Ambiente {
        config: ConfigLlm::nova(entrada, &chave_api, OffsetDateTime::now_utc()).unwrap(),
        chave: chave.to_string(),
        usos: Mutex::default(),
    })
}

impl Ambiente {
    pub fn usuario_id(&self) -> UsuarioId {
        self.config.usuario_id()
    }
}

pub async fn executar_caso(
    caso: Caso,
    chave: &str,
    provedor: ProvedorLlm,
    padrao: ModeloPadrao,
) -> Resultado {
    let chave_api = ChaveApi::new(chave).unwrap();
    let ambiente = montar_ambiente(chave, provedor);
    let gerador = montar_gerador(&ambiente, padrao);

    let inicio = Instant::now();
    let gerado = gerar(&caso, &ambiente, gerador).await;
    let duracao = inicio.elapsed();
    let geracao = match gerado {
        Ok(gerado) => Ok(conferir(&caso, gerado, provedor, &chave_api).await),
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

async fn conferir(caso: &Caso, gerado: Gerado, provedor: ProvedorLlm, chave: &ChaveApi) -> Avaliado {
    let texto = gerado.plano.to_string().to_lowercase();
    let mut textos_proibidos_achados = Vec::new();
    for proibido in &caso.textos_proibidos {
        if texto.contains(&proibido.to_lowercase()) {
            textos_proibidos_achados.push(proibido.clone());
        }
    }
    Avaliado {
        plano: gerado.plano,
        textos_proibidos_achados,
        avaliacao: avaliar(
            gerado.instrucoes_do_juiz,
            &gerado.mensagem_ao_juiz,
            provedor,
            chave,
        )
        .await,
    }
}
