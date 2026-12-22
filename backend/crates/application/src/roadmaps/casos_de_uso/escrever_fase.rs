use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::{AutorFase, EdicaoFase, EntradaEdicaoFase, FaseId, RoadmapId};

use crate::compartilhado::{ErroAplicacao, ErroRepositorio, Relogio};
use crate::roadmaps::portas::RepositorioTrilha;

pub struct EntradaEscreverFase {
    pub usuario_id: UsuarioId,
    pub roadmap_id: RoadmapId,
    pub fase_id: FaseId,
    pub conteudo: EntradaEdicaoFase,
}

/// A pessoa escreve a própria fase no lugar de uma rejeitada.
pub struct EscreverFase {
    trilhas: Arc<dyn RepositorioTrilha>,
    relogio: Arc<dyn Relogio>,
}

impl EscreverFase {
    pub fn new(trilhas: Arc<dyn RepositorioTrilha>, relogio: Arc<dyn Relogio>) -> Self {
        Self { trilhas, relogio }
    }

    pub async fn executar(&self, entrada: EntradaEscreverFase) -> Result<(), ErroAplicacao> {
        let aberta = self.trilhas.abrir(entrada.usuario_id, entrada.roadmap_id).await?;
        let Some(mut aberta) = aberta else {
            return Err(ErroAplicacao::RoadmapNaoEncontrado);
        };
        let mut trilha = aberta.trilha();
        trilha.reescrever(entrada.fase_id)?;

        let ordem = trilha.posicao_da_fase(entrada.fase_id)? + 1;
        let edicao = EdicaoFase::nova(ordem, entrada.conteudo)?;
        let agora = self.relogio.agora();
        let autor = Some(AutorFase::Pessoa);
        match aberta
            .gravar_conteudo(entrada.fase_id, &edicao, autor, agora)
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
    use domain::roadmaps::{ErroTrilha, StatusFase};

    #[tokio::test]
    async fn escreve_so_no_lugar_da_rejeitada() {
        let trilhas = RepositorioTrilhaFake::rascunho();
        let caso = EscreverFase::new(Arc::new(trilhas.clone()), relogio_parado());
        let entrada = || EntradaEscreverFase {
            usuario_id: trilhas.usuario_id,
            roadmap_id: trilhas.roadmap_id,
            fase_id: trilhas.fase(0).id,
            conteudo: conteudo("Minha fase"),
        };

        let proposta = caso.executar(entrada()).await.unwrap_err();
        assert_eq!(proposta, ErroAplicacao::Trilha(ErroTrilha::StatusNaoPermite));

        trilhas.rejeitar(0);
        caso.executar(entrada()).await.unwrap();
        assert_eq!(trilhas.fase(0).status, StatusFase::Proposed);
        assert_eq!(
            trilhas.escritas(),
            [("Minha fase".to_string(), Some(AutorFase::Pessoa))]
        );
    }
}
