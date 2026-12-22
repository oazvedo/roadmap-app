use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::roadmaps::*;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use super::leitura::{DetalhesFase, DetalhesRoadmap, ResumoRoadmap};
use super::portas::{ConsultaRoadmaps, RepositorioTrilha, TrilhaAberta};
use crate::compartilhado::{ErroRepositorio, Relogio, RequisicaoPagina, ResultadoPaginado};
use crate::ia::fakes::BancoIa;

pub fn relogio_parado() -> Arc<dyn Relogio> {
    Arc::new(BancoIa::default())
}

pub fn conteudo(titulo: &str) -> EntradaEdicaoFase {
    EntradaEdicaoFase {
        dados: DadosFase {
            titulo: titulo.to_string(),
            objetivo: "Objetivo".to_string(),
            semanas_estimadas: None,
            topicos: vec!["Tópico".to_string()],
            tarefas: vec![Tarefa {
                titulo: "Tarefa".to_string(),
                tipo: TipoTarefa::Study,
                obrigatoria: true,
            }],
            skills: vec![Skill {
                nome: "Skill".to_string(),
                tipo: TipoSkill::Hard,
                categoria: None,
                tarefas: Vec::new(),
            }],
        },
        ids_das_tarefas: vec![None],
        ids_das_skills: vec![None],
    }
}

#[derive(Clone)]
struct Banco {
    trilha: Trilha,
    outro_ativo: bool,
    conflita: bool,
    /// Título e autor de cada conteúdo gravado.
    escritas: Vec<(String, Option<AutorFase>)>,
    atualizada_em: OffsetDateTime,
}

#[derive(Clone)]
pub struct RepositorioTrilhaFake {
    pub usuario_id: UsuarioId,
    pub roadmap_id: RoadmapId,
    banco: Arc<Mutex<Banco>>,
}

impl RepositorioTrilhaFake {
    /// Duas fases propostas, cada uma com uma tarefa obrigatória.
    pub fn rascunho() -> Self {
        let mut fases = Vec::new();
        for _ in 0..2 {
            fases.push(FaseDaTrilha {
                id: FaseId::from(Uuid::new_v4()),
                status: StatusFase::Proposed,
                tarefas: vec![TarefaDaTrilha {
                    id: TarefaId::from(Uuid::new_v4()),
                    status: StatusTarefa::Todo,
                    obrigatoria: true,
                }],
            });
        }
        Self {
            usuario_id: UsuarioId::new(),
            roadmap_id: RoadmapId::new(),
            banco: Arc::new(Mutex::new(Banco {
                trilha: Trilha::new(StatusRoadmap::Draft, fases),
                outro_ativo: false,
                conflita: false,
                escritas: Vec::new(),
                atualizada_em: OffsetDateTime::UNIX_EPOCH,
            })),
        }
    }

    pub fn com_outro_ativo(&self) {
        self.banco.lock().unwrap().outro_ativo = true;
    }

    pub fn conflitar_ao_salvar(&self) {
        self.banco.lock().unwrap().conflita = true;
    }

    pub fn rejeitar(&self, posicao: usize) {
        let fase_id = self.fase(posicao).id;
        self.banco.lock().unwrap().trilha.rejeitar(fase_id).unwrap();
    }

    pub fn aceitar_todas(&self) {
        let mut banco = self.banco.lock().unwrap();
        for fase in banco.trilha.clone().fases() {
            banco.trilha.aceitar(fase.id).unwrap();
        }
    }

    /// Como se outra aba salvasse a fase.
    pub fn mudar_em_outra_aba(&self) {
        self.banco.lock().unwrap().atualizada_em += Duration::seconds(1);
    }

    pub fn escritas(&self) -> Vec<(String, Option<AutorFase>)> {
        self.banco.lock().unwrap().escritas.clone()
    }

    pub fn tem_outro_ativo(&self) -> bool {
        self.banco.lock().unwrap().outro_ativo
    }

    pub fn status(&self) -> StatusRoadmap {
        self.banco.lock().unwrap().trilha.status()
    }

    pub fn fase(&self, posicao: usize) -> FaseDaTrilha {
        self.banco.lock().unwrap().trilha.fases()[posicao].clone()
    }
}

#[async_trait]
impl RepositorioTrilha for RepositorioTrilhaFake {
    async fn abrir(
        &self,
        usuario_id: UsuarioId,
        roadmap_id: RoadmapId,
    ) -> Result<Option<Box<dyn TrilhaAberta>>, ErroRepositorio> {
        if usuario_id != self.usuario_id || roadmap_id != self.roadmap_id {
            return Ok(None);
        }
        Ok(Some(Box::new(TrilhaAbertaFake {
            copia: self.banco.lock().unwrap().clone(),
            banco: self.banco.clone(),
        })))
    }
}

#[async_trait]
impl ConsultaRoadmaps for RepositorioTrilhaFake {
    async fn listar(
        &self,
        _usuario_id: UsuarioId,
        _pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<ResumoRoadmap>, ErroRepositorio> {
        Err(ErroRepositorio::Falha("só a busca é usada aqui".to_string()))
    }

    /// Sempre com a data da primeira leitura.
    async fn buscar(
        &self,
        usuario_id: UsuarioId,
        roadmap_id: RoadmapId,
    ) -> Result<Option<DetalhesRoadmap>, ErroRepositorio> {
        if usuario_id != self.usuario_id || roadmap_id != self.roadmap_id {
            return Ok(None);
        }
        let mut fases = Vec::new();
        for (posicao, fase) in self.banco.lock().unwrap().trilha.fases().iter().enumerate() {
            fases.push(DetalhesFase {
                id: fase.id.para_uuid(),
                ordem: i16::try_from(posicao + 1).unwrap(),
                titulo: format!("Fase {}", posicao + 1),
                objetivo: "Objetivo".to_string(),
                topicos: vec!["Tópico".to_string()],
                semanas_estimadas: Some(4),
                status: fase.status.como_texto().to_string(),
                atualizada_em: OffsetDateTime::UNIX_EPOCH,
                tarefas: Vec::new(),
                skills: Vec::new(),
            });
        }
        Ok(Some(DetalhesRoadmap {
            id: roadmap_id.para_uuid(),
            cargo_atual: "Pleno".to_string(),
            cargo_alvo: "Tech Lead".to_string(),
            anos_experiencia: None,
            stack: Vec::new(),
            horas_por_semana: None,
            prazo: None,
            objetivos: None,
            status: "draft".to_string(),
            criado_em: OffsetDateTime::UNIX_EPOCH,
            fases,
        }))
    }
}

/// Trabalha numa cópia: sem `salvar`, o banco continua como estava.
struct TrilhaAbertaFake {
    copia: Banco,
    banco: Arc<Mutex<Banco>>,
}

#[async_trait]
impl TrilhaAberta for TrilhaAbertaFake {
    fn trilha(&self) -> Trilha {
        self.copia.trilha.clone()
    }

    async fn tem_outro_roadmap_ativo(&mut self) -> Result<bool, ErroRepositorio> {
        Ok(self.copia.outro_ativo)
    }

    async fn arquivar_outro_roadmap_ativo(&mut self, _agora: OffsetDateTime) -> Result<(), ErroRepositorio> {
        self.copia.outro_ativo = false;
        Ok(())
    }

    async fn fase_atualizada_em(&mut self, _fase_id: FaseId) -> Result<OffsetDateTime, ErroRepositorio> {
        Ok(self.copia.atualizada_em)
    }

    async fn gravar_conteudo(
        &mut self,
        _fase_id: FaseId,
        edicao: &EdicaoFase,
        autor: Option<AutorFase>,
        _agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio> {
        let titulo = edicao.conteudo().titulo().to_string();
        self.copia.escritas.push((titulo, autor));
        Ok(())
    }

    async fn concluir_chave(&mut self, _chave: ChaveIdempotencia) -> Result<(), ErroRepositorio> {
        Ok(())
    }

    async fn salvar(
        mut self: Box<Self>,
        trilha: &Trilha,
        _agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio> {
        if self.copia.conflita {
            return Err(ErroRepositorio::Conflito);
        }
        self.copia.trilha = trilha.clone();
        *self.banco.lock().unwrap() = self.copia;
        Ok(())
    }
}
