use uuid::Uuid;

use super::{ErroTrilha, StatusFase, StatusRoadmap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FaseId(Uuid);

impl FaseId {
    pub fn para_uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for FaseId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TarefaId(Uuid);

impl TarefaId {
    pub fn para_uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for TarefaId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusTarefa {
    Todo,
    InProgress,
    Done,
    Skipped,
}

impl StatusTarefa {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::Done => "done",
            Self::Skipped => "skipped",
        }
    }

    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto {
            "todo" => Some(Self::Todo),
            "in_progress" => Some(Self::InProgress),
            "done" => Some(Self::Done),
            "skipped" => Some(Self::Skipped),
            _ => None,
        }
    }

    fn esta_resolvida(self) -> bool {
        matches!(self, Self::Done | Self::Skipped)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TarefaDaTrilha {
    pub id: TarefaId,
    pub status: StatusTarefa,
    pub obrigatoria: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaseDaTrilha {
    pub id: FaseId,
    pub status: StatusFase,
    pub tarefas: Vec<TarefaDaTrilha>,
}

/// Só o andamento do roadmap (RF-04). As fases vêm na ordem em que são seguidas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trilha {
    status: StatusRoadmap,
    fases: Vec<FaseDaTrilha>,
}

impl Trilha {
    pub fn new(status: StatusRoadmap, fases: Vec<FaseDaTrilha>) -> Self {
        Self { status, fases }
    }

    pub fn status(&self) -> StatusRoadmap {
        self.status
    }

    pub fn fases(&self) -> &[FaseDaTrilha] {
        &self.fases
    }

    pub fn aceitar(&mut self, fase_id: FaseId) -> Result<(), ErroTrilha> {
        let posicao = self.posicao_da_fase(fase_id)?;
        if foi_aceita(self.fases[posicao].status) {
            return Ok(());
        }
        self.exigir_aberto()?;
        if posicao > 0 && !foi_aceita(self.fases[posicao - 1].status) {
            return Err(ErroTrilha::FaseAnteriorNaoAceita);
        }
        if self.fases[posicao].status == StatusFase::Rejected {
            return Err(ErroTrilha::StatusNaoPermite);
        }

        self.fases[posicao].status = StatusFase::Accepted;
        self.status = StatusRoadmap::Active;
        Ok(())
    }

    pub fn rejeitar(&mut self, fase_id: FaseId) -> Result<(), ErroTrilha> {
        let posicao = self.posicao_da_fase(fase_id)?;
        match self.fases[posicao].status {
            StatusFase::Rejected => Ok(()),
            StatusFase::Proposed => {
                self.exigir_aberto()?;
                self.fases[posicao].status = StatusFase::Rejected;
                Ok(())
            }
            _ => Err(ErroTrilha::StatusNaoPermite),
        }
    }

    /// A primeira tarefa concluída ou dispensada coloca a fase em andamento.
    pub fn mudar_tarefa(&mut self, tarefa_id: TarefaId, status: StatusTarefa) -> Result<(), ErroTrilha> {
        let (posicao_fase, posicao_tarefa) = self.posicao_da_tarefa(tarefa_id)?;
        self.exigir_aberto()?;
        let fase = &mut self.fases[posicao_fase];
        if !esta_em_curso(fase.status) {
            return Err(ErroTrilha::StatusNaoPermite);
        }

        fase.tarefas[posicao_tarefa].status = status;
        if status != StatusTarefa::Todo {
            fase.status = StatusFase::InProgress;
        }
        Ok(())
    }

    pub fn concluir(&mut self, fase_id: FaseId) -> Result<(), ErroTrilha> {
        let posicao = self.posicao_da_fase(fase_id)?;
        if self.fases[posicao].status == StatusFase::Completed {
            return Ok(());
        }
        self.exigir_aberto()?;
        if !esta_em_curso(self.fases[posicao].status) {
            return Err(ErroTrilha::StatusNaoPermite);
        }
        for tarefa in &self.fases[posicao].tarefas {
            if tarefa.obrigatoria && !tarefa.status.esta_resolvida() {
                return Err(ErroTrilha::TarefasObrigatoriasAbertas);
            }
        }

        self.fases[posicao].status = StatusFase::Completed;
        if self.todas_concluidas() {
            self.status = StatusRoadmap::Completed;
        }
        Ok(())
    }

    /// Editar não muda o status; fase concluída ou rejeitada não é editada.
    pub fn conferir_edicao(&self, fase_id: FaseId) -> Result<(), ErroTrilha> {
        let posicao = self.posicao_da_fase(fase_id)?;
        self.exigir_aberto()?;
        let status = self.fases[posicao].status;
        if status == StatusFase::Proposed || esta_em_curso(status) {
            return Ok(());
        }
        Err(ErroTrilha::StatusNaoPermite)
    }

    /// Escrita no lugar da rejeitada, a fase volta a ser proposta.
    pub fn reescrever(&mut self, fase_id: FaseId) -> Result<(), ErroTrilha> {
        let posicao = self.posicao_da_fase(fase_id)?;
        self.exigir_aberto()?;
        if self.fases[posicao].status != StatusFase::Rejected {
            return Err(ErroTrilha::StatusNaoPermite);
        }
        self.fases[posicao].status = StatusFase::Proposed;
        Ok(())
    }

    /// Outra versão no mesmo lugar, só para a fase ainda não aceita; a rejeitada volta a ser proposta.
    pub fn regenerar(&mut self, fase_id: FaseId) -> Result<(), ErroTrilha> {
        let posicao = self.posicao_da_fase(fase_id)?;
        self.exigir_aberto()?;
        if foi_aceita(self.fases[posicao].status) {
            return Err(ErroTrilha::StatusNaoPermite);
        }
        self.fases[posicao].status = StatusFase::Proposed;
        Ok(())
    }

    /// As aceitas ficam no começo, como estão; `ids` traz todas as outras, na nova ordem.
    pub fn reordenar(&mut self, ids: &[FaseId]) -> Result<(), ErroTrilha> {
        self.exigir_aberto()?;
        let mut nova_ordem = Vec::new();
        for fase in &self.fases {
            if foi_aceita(fase.status) {
                nova_ordem.push(fase.clone());
            }
        }
        for id in ids {
            if nova_ordem.iter().any(|fase| fase.id == *id) {
                return Err(ErroTrilha::OrdemInvalida);
            }
            let posicao = self.posicao_da_fase(*id)?;
            nova_ordem.push(self.fases[posicao].clone());
        }
        if nova_ordem.len() != self.fases.len() {
            return Err(ErroTrilha::OrdemInvalida);
        }
        self.fases = nova_ordem;
        Ok(())
    }

    pub fn posicao_da_fase(&self, fase_id: FaseId) -> Result<usize, ErroTrilha> {
        for (posicao, fase) in self.fases.iter().enumerate() {
            if fase.id == fase_id {
                return Ok(posicao);
            }
        }
        Err(ErroTrilha::FaseNaoEncontrada)
    }

    fn exigir_aberto(&self) -> Result<(), ErroTrilha> {
        match self.status {
            StatusRoadmap::Draft | StatusRoadmap::Active => Ok(()),
            StatusRoadmap::Completed | StatusRoadmap::Archived => Err(ErroTrilha::RoadmapEncerrado),
        }
    }

    fn todas_concluidas(&self) -> bool {
        for fase in &self.fases {
            if fase.status != StatusFase::Completed {
                return false;
            }
        }
        true
    }

    fn posicao_da_tarefa(&self, tarefa_id: TarefaId) -> Result<(usize, usize), ErroTrilha> {
        for (posicao_fase, fase) in self.fases.iter().enumerate() {
            for (posicao_tarefa, tarefa) in fase.tarefas.iter().enumerate() {
                if tarefa.id == tarefa_id {
                    return Ok((posicao_fase, posicao_tarefa));
                }
            }
        }
        Err(ErroTrilha::TarefaNaoEncontrada)
    }
}

fn foi_aceita(status: StatusFase) -> bool {
    esta_em_curso(status) || status == StatusFase::Completed
}

fn esta_em_curso(status: StatusFase) -> bool {
    matches!(status, StatusFase::Accepted | StatusFase::InProgress)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tarefa(obrigatoria: bool) -> TarefaDaTrilha {
        TarefaDaTrilha {
            id: TarefaId::from(Uuid::new_v4()),
            status: StatusTarefa::Todo,
            obrigatoria,
        }
    }

    /// Cada fase tem uma tarefa obrigatória e uma opcional, nessa ordem.
    fn trilha(status: StatusRoadmap, fases: &[StatusFase]) -> Trilha {
        let mut montadas = Vec::new();
        for status in fases {
            montadas.push(FaseDaTrilha {
                id: FaseId::from(Uuid::new_v4()),
                status: *status,
                tarefas: vec![tarefa(true), tarefa(false)],
            });
        }
        Trilha::new(status, montadas)
    }

    fn rascunho() -> Trilha {
        trilha(
            StatusRoadmap::Draft,
            &[StatusFase::Proposed, StatusFase::Proposed],
        )
    }

    fn ativa() -> Trilha {
        trilha(
            StatusRoadmap::Active,
            &[StatusFase::Accepted, StatusFase::Proposed],
        )
    }

    /// A operação deve falhar com o erro e deixar a trilha como estava.
    fn recusa(mut trilha: Trilha, erro: ErroTrilha, operacao: fn(&mut Trilha) -> Result<(), ErroTrilha>) {
        let antes = trilha.clone();
        assert_eq!(operacao(&mut trilha), Err(erro));
        assert_eq!(trilha, antes);
    }

    #[test]
    fn aceitar_a_primeira_fase_ativa_o_roadmap() {
        let mut trilha = rascunho();
        let primeira = trilha.fases[0].id;

        trilha.aceitar(primeira).unwrap();

        assert_eq!(trilha.fases[0].status, StatusFase::Accepted);
        assert_eq!(trilha.fases[1].status, StatusFase::Proposed);
        assert_eq!(trilha.status, StatusRoadmap::Active);
    }

    #[test]
    fn fase_so_e_aceita_depois_da_anterior() {
        recusa(rascunho(), ErroTrilha::FaseAnteriorNaoAceita, |t| {
            t.aceitar(t.fases[1].id)
        });
        let com_rejeitada = trilha(
            StatusRoadmap::Draft,
            &[StatusFase::Rejected, StatusFase::Proposed],
        );
        recusa(com_rejeitada, ErroTrilha::FaseAnteriorNaoAceita, |t| {
            t.aceitar(t.fases[1].id)
        });

        for anterior in [
            StatusFase::Accepted,
            StatusFase::InProgress,
            StatusFase::Completed,
        ] {
            let mut trilha = trilha(StatusRoadmap::Active, &[anterior, StatusFase::Proposed]);
            let segunda = trilha.fases[1].id;
            trilha.aceitar(segunda).unwrap();
            assert_eq!(trilha.fases[1].status, StatusFase::Accepted);
        }
    }

    #[test]
    fn repetir_o_aceite_nao_volta_a_fase_em_andamento() {
        let mut trilha = trilha(StatusRoadmap::Active, &[StatusFase::InProgress]);
        let antes = trilha.clone();

        trilha.aceitar(antes.fases[0].id).unwrap();

        assert_eq!(trilha, antes);
    }

    #[test]
    fn so_fase_proposta_e_rejeitada() {
        let mut rejeitada = rascunho();
        let primeira = rejeitada.fases[0].id;
        rejeitada.rejeitar(primeira).unwrap();
        rejeitada.rejeitar(primeira).unwrap();
        assert_eq!(rejeitada.fases[0].status, StatusFase::Rejected);
        assert_eq!(rejeitada.status, StatusRoadmap::Draft);

        recusa(rejeitada, ErroTrilha::StatusNaoPermite, |t| {
            t.aceitar(t.fases[0].id)
        });
        recusa(ativa(), ErroTrilha::StatusNaoPermite, |t| {
            t.rejeitar(t.fases[0].id)
        });
    }

    #[test]
    fn resolver_uma_tarefa_coloca_a_fase_em_andamento() {
        for status in [StatusTarefa::Done, StatusTarefa::Skipped] {
            let mut trilha = ativa();
            let tarefa = trilha.fases[0].tarefas[0].id;

            trilha.mudar_tarefa(tarefa, status).unwrap();
            assert_eq!(trilha.fases[0].tarefas[0].status, status);
            assert_eq!(trilha.fases[0].status, StatusFase::InProgress);

            trilha.mudar_tarefa(tarefa, StatusTarefa::Todo).unwrap();
            assert_eq!(trilha.fases[0].tarefas[0].status, StatusTarefa::Todo);
            assert_eq!(trilha.fases[0].status, StatusFase::InProgress);
        }
    }

    #[test]
    fn tarefa_de_fase_proposta_ou_concluida_nao_muda() {
        recusa(rascunho(), ErroTrilha::StatusNaoPermite, |t| {
            t.mudar_tarefa(t.fases[0].tarefas[0].id, StatusTarefa::Done)
        });
        let concluida = trilha(
            StatusRoadmap::Active,
            &[StatusFase::Completed, StatusFase::Accepted],
        );
        recusa(concluida, ErroTrilha::StatusNaoPermite, |t| {
            t.mudar_tarefa(t.fases[0].tarefas[0].id, StatusTarefa::Todo)
        });
    }

    #[test]
    fn concluir_exige_so_as_tarefas_obrigatorias() {
        recusa(ativa(), ErroTrilha::TarefasObrigatoriasAbertas, |t| {
            t.concluir(t.fases[0].id)
        });
        recusa(rascunho(), ErroTrilha::StatusNaoPermite, |t| {
            t.concluir(t.fases[0].id)
        });

        for status in [StatusTarefa::Done, StatusTarefa::Skipped] {
            let mut trilha = ativa();
            let obrigatoria = trilha.fases[0].tarefas[0].id;
            let fase = trilha.fases[0].id;
            trilha.mudar_tarefa(obrigatoria, status).unwrap();

            trilha.concluir(fase).unwrap();

            assert_eq!(trilha.fases[0].status, StatusFase::Completed);
            assert_eq!(trilha.status, StatusRoadmap::Active);
        }
    }

    #[test]
    fn concluir_a_ultima_fase_conclui_o_roadmap() {
        let mut trilha = trilha(
            StatusRoadmap::Active,
            &[StatusFase::Completed, StatusFase::InProgress],
        );
        trilha.fases[1].tarefas[0].status = StatusTarefa::Done;
        let ultima = trilha.fases[1].id;

        trilha.concluir(ultima).unwrap();
        trilha.concluir(ultima).unwrap();

        assert_eq!(trilha.status, StatusRoadmap::Completed);
    }

    #[test]
    fn edita_fase_proposta_ou_em_curso() {
        for (status, resultado) in [
            (StatusFase::Proposed, Ok(())),
            (StatusFase::Accepted, Ok(())),
            (StatusFase::InProgress, Ok(())),
            (StatusFase::Completed, Err(ErroTrilha::StatusNaoPermite)),
            (StatusFase::Rejected, Err(ErroTrilha::StatusNaoPermite)),
        ] {
            let trilha = trilha(StatusRoadmap::Active, &[status, StatusFase::Proposed]);
            assert_eq!(
                trilha.conferir_edicao(trilha.fases[0].id),
                resultado,
                "{status:?}"
            );
        }
    }

    #[test]
    fn so_fase_rejeitada_e_reescrita_e_volta_a_ser_proposta() {
        let mut com_rejeitada = trilha(StatusRoadmap::Draft, &[StatusFase::Rejected]);
        let fase = com_rejeitada.fases[0].id;
        com_rejeitada.reescrever(fase).unwrap();
        assert_eq!(com_rejeitada.fases[0].status, StatusFase::Proposed);

        recusa(com_rejeitada, ErroTrilha::StatusNaoPermite, |t| {
            t.reescrever(t.fases[0].id)
        });
    }

    #[test]
    fn reordena_so_as_fases_ainda_nao_aceitas() {
        let mut trilha = trilha(
            StatusRoadmap::Active,
            &[StatusFase::Accepted, StatusFase::Proposed, StatusFase::Rejected],
        );
        let [aceita, segunda, terceira] = [0, 1, 2].map(|posicao| trilha.fases[posicao].id);

        trilha.reordenar(&[terceira, segunda]).unwrap();
        assert_eq!(
            [0, 1, 2].map(|posicao| trilha.fases[posicao].id),
            [aceita, terceira, segunda]
        );

        let antes = trilha.clone();
        for ids in [
            vec![segunda],
            vec![segunda, segunda],
            vec![aceita, segunda, terceira],
        ] {
            assert_eq!(trilha.reordenar(&ids), Err(ErroTrilha::OrdemInvalida));
        }
        assert_eq!(trilha, antes);
    }

    #[test]
    fn roadmap_arquivado_nao_muda() {
        let arquivada = || {
            trilha(
                StatusRoadmap::Archived,
                &[StatusFase::Accepted, StatusFase::Proposed],
            )
        };
        recusa(arquivada(), ErroTrilha::RoadmapEncerrado, |t| {
            t.aceitar(t.fases[1].id)
        });
        recusa(arquivada(), ErroTrilha::RoadmapEncerrado, |t| {
            t.rejeitar(t.fases[1].id)
        });
        recusa(arquivada(), ErroTrilha::RoadmapEncerrado, |t| {
            t.concluir(t.fases[0].id)
        });
        recusa(arquivada(), ErroTrilha::RoadmapEncerrado, |t| {
            t.mudar_tarefa(t.fases[0].tarefas[0].id, StatusTarefa::Done)
        });
    }

    #[test]
    fn fase_e_tarefa_desconhecidas_sao_recusadas() {
        recusa(ativa(), ErroTrilha::FaseNaoEncontrada, |t| {
            t.aceitar(FaseId::from(Uuid::new_v4()))
        });
        recusa(ativa(), ErroTrilha::TarefaNaoEncontrada, |t| {
            t.mudar_tarefa(TarefaId::from(Uuid::new_v4()), StatusTarefa::Done)
        });
    }
}
