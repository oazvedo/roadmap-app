use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use domain::compartilhado::UsuarioId;
use domain::roadmaps::*;
use time::OffsetDateTime;
use uuid::Uuid;

use super::portas::{RepositorioTrilha, TrilhaAberta};
use crate::compartilhado::{ErroRepositorio, Relogio};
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
        Ok(OffsetDateTime::UNIX_EPOCH)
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
