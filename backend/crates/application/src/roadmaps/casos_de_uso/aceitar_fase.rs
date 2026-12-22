use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::{FaseId, RoadmapId, StatusRoadmap};

use crate::compartilhado::{ErroAplicacao, ErroRepositorio, Relogio};
use crate::roadmaps::portas::RepositorioTrilha;

pub struct EntradaAceitarFase {
    pub usuario_id: UsuarioId,
    pub roadmap_id: RoadmapId,
    pub fase_id: FaseId,
    /// A pessoa confirmou que o roadmap ativo pode ser arquivado para este entrar no lugar.
    pub arquivar_ativo: bool,
}

pub struct AceitarFase {
    trilhas: Arc<dyn RepositorioTrilha>,
    relogio: Arc<dyn Relogio>,
}

impl AceitarFase {
    pub fn new(trilhas: Arc<dyn RepositorioTrilha>, relogio: Arc<dyn Relogio>) -> Self {
        Self { trilhas, relogio }
    }

    pub async fn executar(&self, entrada: EntradaAceitarFase) -> Result<(), ErroAplicacao> {
        let aberta = self.trilhas.abrir(entrada.usuario_id, entrada.roadmap_id).await?;
        let Some(mut aberta) = aberta else {
            return Err(ErroAplicacao::RoadmapNaoEncontrado);
        };
        let agora = self.relogio.agora();
        let mut trilha = aberta.trilha();
        let era_rascunho = trilha.status() == StatusRoadmap::Draft;
        trilha.aceitar(entrada.fase_id)?;

        if era_rascunho && aberta.tem_outro_roadmap_ativo().await? {
            if !entrada.arquivar_ativo {
                return Err(ErroAplicacao::OutroRoadmapAtivo);
            }
            aberta.arquivar_outro_roadmap_ativo(agora).await?;
        }

        match aberta.salvar(&trilha, agora).await {
            // Outro rascunho foi ativado entre a conferência e a gravação.
            Err(ErroRepositorio::Conflito) => Err(ErroAplicacao::OutroRoadmapAtivo),
            resultado => Ok(resultado?),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::roadmaps::fake_trilha::{RepositorioTrilhaFake, relogio_parado};
    use domain::roadmaps::{ErroTrilha, StatusFase};

    type Fake = RepositorioTrilhaFake;

    async fn aceitar(trilhas: &Fake, fase: usize, arquivar_ativo: bool) -> Result<(), ErroAplicacao> {
        AceitarFase::new(Arc::new(trilhas.clone()), relogio_parado())
            .executar(EntradaAceitarFase {
                usuario_id: trilhas.usuario_id,
                roadmap_id: trilhas.roadmap_id,
                fase_id: trilhas.fase(fase).id,
                arquivar_ativo,
            })
            .await
    }

    #[tokio::test]
    async fn ca_04_2_aceitar_a_primeira_fase_ativa_o_roadmap() {
        let trilhas = RepositorioTrilhaFake::rascunho();

        aceitar(&trilhas, 0, false).await.unwrap();

        assert_eq!(trilhas.fase(0).status, StatusFase::Accepted);
        assert_eq!(trilhas.status(), StatusRoadmap::Active);
    }

    #[tokio::test]
    async fn ca_04_5_fora_de_ordem_nao_grava_nada() {
        let trilhas = RepositorioTrilhaFake::rascunho();

        let erro = aceitar(&trilhas, 1, false).await.unwrap_err();

        assert_eq!(erro, ErroAplicacao::Trilha(ErroTrilha::FaseAnteriorNaoAceita));
        assert_eq!(trilhas.status(), StatusRoadmap::Draft);
    }

    #[tokio::test]
    async fn outro_roadmap_ativo_so_e_arquivado_com_confirmacao() {
        let trilhas = RepositorioTrilhaFake::rascunho();
        trilhas.com_outro_ativo();

        let erro = aceitar(&trilhas, 0, false).await.unwrap_err();
        assert_eq!(erro, ErroAplicacao::OutroRoadmapAtivo);
        assert_eq!(trilhas.status(), StatusRoadmap::Draft);
        assert!(trilhas.tem_outro_ativo());

        aceitar(&trilhas, 0, true).await.unwrap();
        assert_eq!(trilhas.status(), StatusRoadmap::Active);
        assert!(!trilhas.tem_outro_ativo());
    }

    #[tokio::test]
    async fn conflito_ao_gravar_vira_outro_roadmap_ativo() {
        let trilhas = RepositorioTrilhaFake::rascunho();
        trilhas.conflitar_ao_salvar();

        let erro = aceitar(&trilhas, 0, false).await.unwrap_err();

        assert_eq!(erro, ErroAplicacao::OutroRoadmapAtivo);
    }
}
