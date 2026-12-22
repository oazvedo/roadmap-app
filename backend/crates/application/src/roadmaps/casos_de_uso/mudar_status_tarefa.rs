use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::{RoadmapId, StatusTarefa, TarefaId};

use crate::compartilhado::{ErroAplicacao, Relogio};
use crate::roadmaps::portas::RepositorioTrilha;

pub struct EntradaMudarStatusTarefa {
    pub usuario_id: UsuarioId,
    pub roadmap_id: RoadmapId,
    pub tarefa_id: TarefaId,
    pub status: StatusTarefa,
}

pub struct MudarStatusTarefa {
    trilhas: Arc<dyn RepositorioTrilha>,
    relogio: Arc<dyn Relogio>,
}

impl MudarStatusTarefa {
    pub fn new(trilhas: Arc<dyn RepositorioTrilha>, relogio: Arc<dyn Relogio>) -> Self {
        Self { trilhas, relogio }
    }

    pub async fn executar(&self, entrada: EntradaMudarStatusTarefa) -> Result<(), ErroAplicacao> {
        let aberta = self.trilhas.abrir(entrada.usuario_id, entrada.roadmap_id).await?;
        let Some(aberta) = aberta else {
            return Err(ErroAplicacao::RoadmapNaoEncontrado);
        };
        let mut trilha = aberta.trilha();
        trilha.mudar_tarefa(entrada.tarefa_id, entrada.status)?;
        aberta.salvar(&trilha, self.relogio.agora()).await?;
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::roadmaps::casos_de_uso::{AceitarFase, ConcluirFase, EntradaAceitarFase};
    use crate::roadmaps::fake_trilha::{RepositorioTrilhaFake, relogio_parado};
    use domain::roadmaps::{ErroTrilha, StatusFase, StatusRoadmap};

    #[tokio::test]
    async fn ca_rf04_6_a_fase_so_e_concluida_com_a_tarefa_obrigatoria_resolvida() {
        let trilhas = RepositorioTrilhaFake::rascunho();
        let porta = Arc::new(trilhas.clone());
        let (usuario_id, roadmap_id) = (trilhas.usuario_id, trilhas.roadmap_id);
        let fase = trilhas.fase(0);
        AceitarFase::new(porta.clone(), relogio_parado())
            .executar(EntradaAceitarFase {
                usuario_id,
                roadmap_id,
                fase_id: fase.id,
                arquivar_ativo: false,
            })
            .await
            .unwrap();
        let concluir = ConcluirFase::new(porta.clone(), relogio_parado());

        let erro = concluir.executar(usuario_id, roadmap_id, fase.id).await;
        assert_eq!(
            erro.unwrap_err(),
            ErroAplicacao::Trilha(ErroTrilha::TarefasObrigatoriasAbertas)
        );

        MudarStatusTarefa::new(porta, relogio_parado())
            .executar(EntradaMudarStatusTarefa {
                usuario_id,
                roadmap_id,
                tarefa_id: fase.tarefas[0].id,
                status: StatusTarefa::Done,
            })
            .await
            .unwrap();
        assert_eq!(trilhas.fase(0).status, StatusFase::InProgress);
        concluir.executar(usuario_id, roadmap_id, fase.id).await.unwrap();
        assert_eq!(trilhas.fase(0).status, StatusFase::Completed);
        assert_eq!(trilhas.status(), StatusRoadmap::Active);
    }
}
