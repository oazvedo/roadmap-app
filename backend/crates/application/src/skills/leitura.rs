use domain::roadmaps::StatusTarefa;
use domain::skills::{HistoricoDaSkill, progresso_da_skill};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct SkillDaFase {
    pub id: Uuid,
    pub nome: String,
    pub tipo: String,
    pub categoria: Option<String>,
    pub historico: HistoricoDaSkill,
    pub tarefas: Vec<TarefaLigada>,
}

#[derive(Debug, Clone, Copy)]
pub struct TarefaLigada {
    pub id: Uuid,
    pub status: StatusTarefa,
}

impl SkillDaFase {
    pub fn progresso(&self) -> u8 {
        let mut status = Vec::new();
        for tarefa in &self.tarefas {
            status.push(tarefa.status);
        }
        progresso_da_skill(self.historico.atual.status, &status)
    }
}
