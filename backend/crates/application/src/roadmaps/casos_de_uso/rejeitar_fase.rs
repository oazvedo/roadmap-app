use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::{FaseId, RoadmapId};

use crate::compartilhado::{ErroAplicacao, Relogio};
use crate::roadmaps::portas::RepositorioTrilha;

pub struct RejeitarFase {
    trilhas: Arc<dyn RepositorioTrilha>,
    relogio: Arc<dyn Relogio>,
}

impl RejeitarFase {
    pub fn new(trilhas: Arc<dyn RepositorioTrilha>, relogio: Arc<dyn Relogio>) -> Self {
        Self { trilhas, relogio }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        roadmap_id: RoadmapId,
        fase_id: FaseId,
    ) -> Result<(), ErroAplicacao> {
        let Some(aberta) = self.trilhas.abrir(usuario_id, roadmap_id).await? else {
            return Err(ErroAplicacao::RoadmapNaoEncontrado);
        };
        let mut trilha = aberta.trilha();
        trilha.rejeitar(fase_id)?;
        aberta.salvar(&trilha, self.relogio.agora()).await?;
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::roadmaps::fake_trilha::{RepositorioTrilhaFake, relogio_parado};
    use domain::roadmaps::StatusFase;

    #[tokio::test]
    async fn rejeita_a_fase_proposta_da_propria_pessoa() {
        let trilhas = RepositorioTrilhaFake::rascunho();
        let caso = RejeitarFase::new(Arc::new(trilhas.clone()), relogio_parado());
        let fase_id = trilhas.fase(0).id;

        let de_outra = caso.executar(UsuarioId::new(), trilhas.roadmap_id, fase_id).await;
        assert_eq!(de_outra.unwrap_err(), ErroAplicacao::RoadmapNaoEncontrado);
        assert_eq!(trilhas.fase(0).status, StatusFase::Proposed);

        caso.executar(trilhas.usuario_id, trilhas.roadmap_id, fase_id)
            .await
            .unwrap();
        assert_eq!(trilhas.fase(0).status, StatusFase::Rejected);
    }
}
