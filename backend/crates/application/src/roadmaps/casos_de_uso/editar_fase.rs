use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::{EdicaoFase, EntradaEdicaoFase, FaseId, RoadmapId};
use time::OffsetDateTime;

use crate::compartilhado::{ErroAplicacao, ErroRepositorio, Relogio};
use crate::roadmaps::portas::RepositorioTrilha;

pub struct EntradaEditarFase {
    pub usuario_id: UsuarioId,
    pub roadmap_id: RoadmapId,
    pub fase_id: FaseId,
    /// A versão que a pessoa tinha na tela ao começar a editar.
    pub atualizada_em: OffsetDateTime,
    pub conteudo: EntradaEdicaoFase,
}

pub struct EditarFase {
    trilhas: Arc<dyn RepositorioTrilha>,
    relogio: Arc<dyn Relogio>,
}

impl EditarFase {
    pub fn new(trilhas: Arc<dyn RepositorioTrilha>, relogio: Arc<dyn Relogio>) -> Self {
        Self { trilhas, relogio }
    }

    pub async fn executar(&self, entrada: EntradaEditarFase) -> Result<(), ErroAplicacao> {
        let aberta = self.trilhas.abrir(entrada.usuario_id, entrada.roadmap_id).await?;
        let Some(mut aberta) = aberta else {
            return Err(ErroAplicacao::RoadmapNaoEncontrado);
        };
        let trilha = aberta.trilha();
        trilha.conferir_edicao(entrada.fase_id)?;
        if aberta.fase_atualizada_em(entrada.fase_id).await? != entrada.atualizada_em {
            return Err(ErroAplicacao::FaseMudou);
        }

        let ordem = trilha.posicao_da_fase(entrada.fase_id)? + 1;
        let edicao = EdicaoFase::nova(ordem, entrada.conteudo)?;
        let agora = self.relogio.agora();
        match aberta
            .gravar_conteudo(entrada.fase_id, &edicao, None, agora)
            .await
        {
            Err(ErroRepositorio::Conflito) => return Err(ErroAplicacao::ItemDeOutraFase),
            resultado => resultado?,
        }
        aberta.salvar(&trilha, agora).await?;
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::roadmaps::fake_trilha::{RepositorioTrilhaFake, conteudo, relogio_parado};
    use domain::roadmaps::{ErroConteudoRoadmap, ErroTrilha};
    use time::Duration;

    async fn editar(
        trilhas: &RepositorioTrilhaFake,
        atualizada_em: OffsetDateTime,
        conteudo: EntradaEdicaoFase,
    ) -> Result<(), ErroAplicacao> {
        EditarFase::new(Arc::new(trilhas.clone()), relogio_parado())
            .executar(EntradaEditarFase {
                usuario_id: trilhas.usuario_id,
                roadmap_id: trilhas.roadmap_id,
                fase_id: trilhas.fase(1).id,
                atualizada_em,
                conteudo,
            })
            .await
    }

    #[tokio::test]
    async fn ca_04_3_grava_a_edicao_sem_mudar_quem_escreveu() {
        let trilhas = RepositorioTrilhaFake::rascunho();

        editar(&trilhas, OffsetDateTime::UNIX_EPOCH, conteudo("Novo título"))
            .await
            .unwrap();

        assert_eq!(trilhas.escritas(), [("Novo título".to_string(), None)]);
    }

    #[tokio::test]
    async fn ca_rf04_3_recusa_a_edicao_feita_sobre_uma_versao_antiga() {
        let trilhas = RepositorioTrilhaFake::rascunho();
        let antes = OffsetDateTime::UNIX_EPOCH - Duration::seconds(1);

        let erro = editar(&trilhas, antes, conteudo("Novo título"))
            .await
            .unwrap_err();

        assert_eq!(erro, ErroAplicacao::FaseMudou);
        assert!(trilhas.escritas().is_empty());
    }

    #[tokio::test]
    async fn recusa_conteudo_invalido_e_fase_rejeitada() {
        let trilhas = RepositorioTrilhaFake::rascunho();
        let agora = OffsetDateTime::UNIX_EPOCH;

        let vazio = editar(&trilhas, agora, conteudo(" ")).await.unwrap_err();
        assert_eq!(
            vazio,
            ErroAplicacao::ConteudoFase(ErroConteudoRoadmap::Texto {
                fase: 2,
                campo: "título"
            })
        );
        assert_eq!(
            vazio.to_string(),
            "Revise a fase 2: título vazio ou longo demais."
        );

        trilhas.rejeitar(1);
        let rejeitada = editar(&trilhas, agora, conteudo("Novo")).await.unwrap_err();
        assert_eq!(rejeitada, ErroAplicacao::Trilha(ErroTrilha::StatusNaoPermite));
        assert!(trilhas.escritas().is_empty());
    }
}
