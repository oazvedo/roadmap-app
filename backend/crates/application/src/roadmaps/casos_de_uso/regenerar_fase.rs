use std::sync::Arc;

use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::roadmaps::{AutorFase, EdicaoFase, ErroTrilha, FaseId, RoadmapId};
use time::OffsetDateTime;

use super::{GerarFase, PedidoFase};
use crate::compartilhado::{ErroAplicacao, Relogio, RequisicaoIdempotente};
use crate::roadmaps::geracao_unica::GeracaoUnica;
use crate::roadmaps::leitura::DetalhesRoadmap;
use crate::roadmaps::portas::{ConsultaRoadmaps, RepositorioTrilha, TrilhaAberta};

const MAXIMO_INSTRUCAO: usize = 500;

pub struct EntradaRegenerarFase {
    pub usuario_id: UsuarioId,
    pub roadmap_id: RoadmapId,
    pub fase_id: FaseId,
    pub instrucao: Option<String>,
}

/// Troca uma fase ainda não aceita por outra versão da IA. As outras fases não mudam (CA-04.4).
pub struct RegenerarFase {
    gerar: GerarFase,
    geracao_unica: Arc<GeracaoUnica>,
    trilhas: Arc<dyn RepositorioTrilha>,
    consulta: Arc<dyn ConsultaRoadmaps>,
    relogio: Arc<dyn Relogio>,
}

impl RegenerarFase {
    pub fn new(
        gerar: GerarFase,
        geracao_unica: Arc<GeracaoUnica>,
        trilhas: Arc<dyn RepositorioTrilha>,
        consulta: Arc<dyn ConsultaRoadmaps>,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            gerar,
            geracao_unica,
            trilhas,
            consulta,
            relogio,
        }
    }

    pub async fn executar(
        &self,
        requisicao: RequisicaoIdempotente,
        entrada: EntradaRegenerarFase,
    ) -> Result<RoadmapId, ErroAplicacao> {
        let regenerar = self.regenerar(entrada, requisicao.chave);
        self.geracao_unica.executar(requisicao, regenerar).await
    }

    async fn regenerar(
        &self,
        entrada: EntradaRegenerarFase,
        chave: ChaveIdempotencia,
    ) -> Result<RoadmapId, ErroAplicacao> {
        let instrucao = limpar_instrucao(entrada.instrucao.as_deref())?;
        // A trava do roadmap não atravessa a chamada ao provedor: aqui só se confere se vale chamá-lo.
        self.abrir(&entrada).await?.trilha().regenerar(entrada.fase_id)?;
        let roadmap = self
            .consulta
            .buscar(entrada.usuario_id, entrada.roadmap_id)
            .await?;
        let Some(roadmap) = roadmap else {
            return Err(ErroAplicacao::RoadmapNaoEncontrado);
        };
        let versao = versao_da_fase(&roadmap, entrada.fase_id)?;

        let pedido = PedidoFase {
            usuario_id: entrada.usuario_id,
            roadmap: &roadmap,
            fase_id: entrada.fase_id,
            instrucao,
        };
        let nova = self.gerar.executar(pedido).await?;
        self.salvar(&entrada, chave, versao, &nova).await?;
        Ok(entrada.roadmap_id)
    }

    async fn abrir(&self, entrada: &EntradaRegenerarFase) -> Result<Box<dyn TrilhaAberta>, ErroAplicacao> {
        match self.trilhas.abrir(entrada.usuario_id, entrada.roadmap_id).await? {
            Some(aberta) => Ok(aberta),
            None => Err(ErroAplicacao::RoadmapNaoEncontrado),
        }
    }

    /// A pessoa pode ter mexido na fase durante a geração; o que ela fez vale mais (CA-04.3).
    async fn salvar(
        &self,
        entrada: &EntradaRegenerarFase,
        chave: ChaveIdempotencia,
        versao: OffsetDateTime,
        nova: &EdicaoFase,
    ) -> Result<(), ErroAplicacao> {
        let mut aberta = self.abrir(entrada).await?;
        if aberta.fase_atualizada_em(entrada.fase_id).await? != versao {
            return Err(ErroAplicacao::FaseMudou);
        }
        let mut trilha = aberta.trilha();
        trilha.regenerar(entrada.fase_id)?;

        let agora = self.relogio.agora();
        aberta
            .gravar_conteudo(entrada.fase_id, nova, Some(AutorFase::Ia), agora)
            .await?;
        aberta.concluir_chave(chave).await?;
        aberta.salvar(&trilha, agora).await?;
        Ok(())
    }
}

fn limpar_instrucao(instrucao: Option<&str>) -> Result<Option<&str>, ErroAplicacao> {
    let texto = instrucao.unwrap_or_default().trim();
    if texto.chars().count() > MAXIMO_INSTRUCAO {
        return Err(ErroAplicacao::InstrucaoLonga);
    }
    Ok((!texto.is_empty()).then_some(texto))
}

fn versao_da_fase(roadmap: &DetalhesRoadmap, fase_id: FaseId) -> Result<OffsetDateTime, ErroAplicacao> {
    for fase in &roadmap.fases {
        if fase.id == fase_id.para_uuid() {
            return Ok(fase.atualizada_em);
        }
    }
    Err(ErroTrilha::FaseNaoEncontrada.into())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::ia::ErroLlm;
    use crate::roadmaps::fake_trilha::{RepositorioTrilhaFake, relogio_parado};
    use crate::roadmaps::fakes::{Cenario, prompt};
    use domain::roadmaps::StatusFase;

    const FASE_DA_IA: &str = r#"{"title":"Outra versão","objective":"Objetivo","estimatedWeeks":3,
        "topics":["a","b","c"],
        "tasks":[{"title":"t1","type":"study"},{"title":"t2","type":"study"},{"title":"t3","type":"study"}],
        "skills":[{"name":"s1","kind":"hard"},{"name":"s2","kind":"hard"},{"name":"s3","kind":"soft"}]}"#;

    struct Regeneracao {
        cenario: Cenario,
        trilhas: RepositorioTrilhaFake,
    }

    impl Regeneracao {
        async fn nova() -> Self {
            let cenario = Cenario::com_chave("anthropic", None).await;
            let mut trilhas = RepositorioTrilhaFake::rascunho();
            trilhas.usuario_id = cenario.requisicao().usuario_id;
            Self { cenario, trilhas }
        }

        async fn pedir(&self, instrucao: &str) -> Result<RoadmapId, ErroAplicacao> {
            let gerar = GerarFase::new(self.cenario.gerador(), relogio_parado(), prompt());
            let trilhas = Arc::new(self.trilhas.clone());
            let entrada = EntradaRegenerarFase {
                usuario_id: self.trilhas.usuario_id,
                roadmap_id: self.trilhas.roadmap_id,
                fase_id: self.trilhas.fase(1).id,
                instrucao: Some(instrucao.to_string()),
            };
            let unica = self.cenario.geracao_unica();
            RegenerarFase::new(gerar, unica, trilhas.clone(), trilhas, relogio_parado())
                .executar(self.cenario.requisicao(), entrada)
                .await
        }
    }

    #[tokio::test]
    async fn ca_04_4_troca_a_fase_rejeitada_e_so_ela() {
        let regeneracao = Regeneracao::nova().await;
        regeneracao.trilhas.rejeitar(1);
        regeneracao.cenario.responder(Ok(FASE_DA_IA));

        regeneracao.pedir(" mais prática ").await.unwrap();

        assert_eq!(regeneracao.trilhas.fase(1).status, StatusFase::Proposed);
        assert_eq!(
            regeneracao.trilhas.escritas(),
            [("Outra versão".to_string(), Some(AutorFase::Ia))]
        );
        let mensagem = &regeneracao.cenario.mensagens()[0];
        assert!(mensagem.contains(r#""instruction":"mais prática""#));
        assert!(mensagem.contains(r#""otherPhases":[{"#));
    }

    #[tokio::test]
    async fn ca_rf04_4_a_falha_mantem_a_fase_como_estava() {
        let regeneracao = Regeneracao::nova().await;
        regeneracao.trilhas.rejeitar(1);
        regeneracao.cenario.responder(Err(ErroLlm::CotaEsgotada));

        let erro = regeneracao.pedir("").await.unwrap_err();

        assert_eq!(erro, ErroAplicacao::FalhaIa(ErroLlm::CotaEsgotada));
        assert_eq!(regeneracao.trilhas.fase(1).status, StatusFase::Rejected);
        assert!(regeneracao.trilhas.escritas().is_empty());
    }

    #[tokio::test]
    async fn ca_04_3_nao_sobrescreve_o_que_mudou_durante_a_geracao() {
        let regeneracao = Regeneracao::nova().await;
        regeneracao.trilhas.mudar_em_outra_aba();
        regeneracao.cenario.responder(Ok(FASE_DA_IA));

        let erro = regeneracao.pedir("").await.unwrap_err();

        assert_eq!(erro, ErroAplicacao::FaseMudou);
        assert!(regeneracao.trilhas.escritas().is_empty());
    }

    #[tokio::test]
    async fn fase_aceita_e_instrucao_longa_nao_chamam_o_provedor() {
        let regeneracao = Regeneracao::nova().await;
        let longa = regeneracao.pedir(&"a".repeat(501)).await.unwrap_err();
        assert_eq!(longa, ErroAplicacao::InstrucaoLonga);

        regeneracao.trilhas.aceitar_todas();
        let aceita = regeneracao.pedir("").await.unwrap_err();
        assert_eq!(aceita, ErroAplicacao::Trilha(ErroTrilha::StatusNaoPermite));
        assert!(regeneracao.cenario.mensagens().is_empty());
    }
}
