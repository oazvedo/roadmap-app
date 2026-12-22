use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::ia::{ProvedorLlm, StatusConfigLlm};
use domain::roadmaps::Roadmap;
use serde_json::json;
use time::OffsetDateTime;
use uuid::Uuid;

use super::casos_de_uso::*;
use super::portas::*;
use super::{DependenciasGerador, GeracaoUnica, GeradorComTentativas, PromptLlm};
use crate::compartilhado::{
    ErroAplicacao, ErroRepositorio, Relogio, RepositorioIdempotencia, RequisicaoIdempotente, Reserva,
};
use crate::ia::ErroLlm;
use crate::ia::casos_de_uso::{EntradaSalvarConfigLlm, ObterChaveParaUso, SalvarConfigLlm};
use crate::ia::fakes::{BancoIa, CHAVE_VALIDA};

pub fn resposta_valida() -> &'static str {
    let fase = r#"{"title":"Fase","objective":"Objetivo","topics":["a","b","c"],
        "tasks":[{"title":"t1","type":"study"},{"title":"t2","type":"study"},{"title":"t3","type":"study"}],
        "skills":[{"name":"s1","kind":"hard"},{"name":"s2","kind":"hard"},{"name":"s3","kind":"soft"}]}"#;
    format!(r#"{{"phases":[{fase},{fase},{fase}]}}"#).leak()
}

pub fn prompt() -> PromptLlm {
    PromptLlm {
        versao: "v1".to_string(),
        instrucoes: "instruções".to_string(),
        schema: "{}".to_string(),
    }
}

#[derive(Default)]
struct Mundo {
    respostas: Mutex<VecDeque<Result<&'static str, ErroLlm>>>,
    mensagens: Mutex<Vec<String>>,
    usos: Mutex<Vec<&'static str>>,
    salvos: Mutex<usize>,
    agora: Mutex<Duration>,
    sem_resposta: Mutex<bool>,
    chaves: Mutex<HashMap<ChaveIdempotencia, Reserva>>,
}

impl Relogio for Mundo {
    fn agora(&self) -> OffsetDateTime {
        OffsetDateTime::UNIX_EPOCH + *self.agora.lock().unwrap()
    }
}

#[async_trait]
impl GeradorLlm for Mundo {
    fn modelo_padrao(&self, provedor: ProvedorLlm) -> Option<String> {
        (provedor != ProvedorLlm::OpenaiCompatible).then(|| "modelo-padrao".to_string())
    }

    async fn gerar_estruturado(&self, pedido: PedidoGeracao<'_>) -> Result<RespostaLlm, FalhaGeracao> {
        self.mensagens.lock().unwrap().push(pedido.mensagem.to_string());
        let sem_resposta = *self.sem_resposta.lock().unwrap();
        if sem_resposta {
            std::future::pending::<()>().await;
        }
        match self.respostas.lock().unwrap().pop_front().unwrap() {
            Ok(texto) => Ok(RespostaLlm {
                texto: texto.to_string(),
                tokens_entrada: Some(10),
                tokens_saida: Some(20),
            }),
            Err(erro) => Err(FalhaGeracao { erro, esperar: None }),
        }
    }
}

#[async_trait]
impl RepositorioRoadmaps for Mundo {
    async fn salvar(
        &self,
        roadmap: &Roadmap,
        chave: Option<ChaveIdempotencia>,
    ) -> Result<(), ErroRepositorio> {
        if let Some(chave) = chave {
            let resposta = json!({ "id": roadmap.id().para_uuid().to_string() });
            let mut chaves = self.chaves.lock().unwrap();
            chaves.insert(chave, Reserva::Concluida { resposta });
        }
        *self.salvos.lock().unwrap() += 1;
        Ok(())
    }
}

#[async_trait]
impl RegistroUsoLlm for Mundo {
    async fn registrar(&self, uso: UsoLlm) {
        self.usos.lock().unwrap().push(uso.status);
    }

    fn registrar_em_segundo_plano(&self, uso: UsoLlm) {
        self.usos.lock().unwrap().push(uso.status);
    }
}

#[async_trait]
impl Pausa for Mundo {
    async fn esperar(&self, duracao: Duration) {
        *self.agora.lock().unwrap() += duracao;
    }
}

#[async_trait]
impl RepositorioIdempotencia for Mundo {
    async fn reservar(
        &self,
        requisicao: &RequisicaoIdempotente,
        _agora: OffsetDateTime,
    ) -> Result<Reserva, ErroRepositorio> {
        let mut chaves = self.chaves.lock().unwrap();
        if let Some(reserva) = chaves.get(&requisicao.chave) {
            return Ok(reserva.clone());
        }
        chaves.insert(requisicao.chave, Reserva::EmAndamento);
        Ok(Reserva::Nova)
    }

    async fn liberar(&self, _usuario_id: UsuarioId, chave: ChaveIdempotencia) -> Result<(), ErroRepositorio> {
        self.chaves.lock().unwrap().remove(&chave);
        Ok(())
    }

    fn liberar_em_segundo_plano(&self, _usuario_id: UsuarioId, chave: ChaveIdempotencia) {
        self.chaves.lock().unwrap().remove(&chave);
    }
}

pub struct Cenario {
    mundo: Arc<Mundo>,
    banco: Arc<BancoIa>,
    usuario_id: UsuarioId,
}

impl Cenario {
    pub async fn com_chave(provedor: &str, modelo: Option<&str>) -> Self {
        let banco = Arc::new(BancoIa::default());
        let usuario_id = UsuarioId::new();
        let url_base = (provedor == "openai_compatible").then(|| "https://gateway.exemplo.com".to_string());
        SalvarConfigLlm::new(banco.clone(), banco.clone(), banco.clone(), banco.clone())
            .executar(EntradaSalvarConfigLlm {
                usuario_id,
                provedor: provedor.to_string(),
                modelo: modelo.map(str::to_string),
                url_base,
                chave: CHAVE_VALIDA.to_string(),
                salvar_mesmo_sem_verificar: false,
            })
            .await
            .unwrap();
        Self {
            mundo: Arc::default(),
            banco,
            usuario_id,
        }
    }

    pub async fn gerar(&self, cargo_alvo: &str) -> Result<Roadmap, ErroAplicacao> {
        self.gerar_roadmap().executar(self.entrada(cargo_alvo)).await
    }

    pub fn geracao_unica(&self) -> Arc<GeracaoUnica> {
        Arc::new(GeracaoUnica::new(self.mundo.clone(), self.mundo.clone()))
    }

    pub fn solicitar_roadmap(&self) -> SolicitarRoadmap {
        SolicitarRoadmap::new(self.gerar_roadmap(), self.geracao_unica())
    }

    pub fn requisicao(&self) -> RequisicaoIdempotente {
        RequisicaoIdempotente {
            usuario_id: self.usuario_id,
            chave: ChaveIdempotencia::from(Uuid::new_v4()),
            metodo: "POST".to_string(),
            caminho: "/roadmaps".to_string(),
            hash_do_corpo: "hash".to_string(),
        }
    }

    fn gerar_roadmap(&self) -> GerarRoadmap {
        GerarRoadmap::new(self.gerador(), self.mundo.clone(), self.mundo.clone(), prompt())
    }

    pub fn gerador(&self) -> Arc<GeradorComTentativas> {
        Arc::new(GeradorComTentativas::new(DependenciasGerador {
            chaves: Arc::new(ObterChaveParaUso::new(self.banco.clone(), self.banco.clone())),
            configs: self.banco.clone(),
            gerador: self.mundo.clone(),
            usos: self.mundo.clone(),
            relogio: self.mundo.clone(),
            pausa: self.mundo.clone(),
        }))
    }

    pub fn entrada(&self, cargo_alvo: &str) -> EntradaGerarRoadmap {
        EntradaGerarRoadmap {
            usuario_id: self.usuario_id,
            chave_idempotencia: None,
            cargo_atual: "Pleno".to_string(),
            cargo_alvo: cargo_alvo.to_string(),
            anos_experiencia: None,
            stack: Vec::new(),
            horas_por_semana: None,
            prazo: None,
            objetivos: None,
        }
    }

    pub fn responder(&self, resposta: Result<&'static str, ErroLlm>) {
        self.mundo.respostas.lock().unwrap().push_back(resposta);
    }

    pub fn nao_responder(&self) {
        *self.mundo.sem_resposta.lock().unwrap() = true;
    }

    pub fn voltar_a_responder(&self, resposta: &'static str) {
        *self.mundo.sem_resposta.lock().unwrap() = false;
        self.responder(Ok(resposta));
    }

    pub fn mensagens(&self) -> Vec<String> {
        self.mundo.mensagens.lock().unwrap().clone()
    }

    pub fn status_dos_usos(&self) -> Vec<&'static str> {
        self.mundo.usos.lock().unwrap().clone()
    }

    pub fn salvos(&self) -> usize {
        *self.mundo.salvos.lock().unwrap()
    }

    pub fn status_da_chave(&self) -> StatusConfigLlm {
        self.banco.configs.lock().unwrap()[0].0.status()
    }
}
