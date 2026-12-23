use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::RoadmapId;
use uuid::Uuid;

use super::geracoes_em_andamento::GeracoesEmAndamento;
use crate::compartilhado::{
    ErroAplicacao, OperacaoUnica, Relogio, RepositorioIdempotencia, RequisicaoIdempotente,
};

/// Gera uma vez só por chave de idempotência e uma de cada vez por pessoa, seja o que for gerado.
pub struct GeracaoUnica {
    operacao_unica: OperacaoUnica,
    em_andamento: GeracoesEmAndamento,
}

impl GeracaoUnica {
    pub fn new(idempotencia: Arc<dyn RepositorioIdempotencia>, relogio: Arc<dyn Relogio>) -> Self {
        Self {
            operacao_unica: OperacaoUnica::new(idempotencia, relogio),
            em_andamento: GeracoesEmAndamento::default(),
        }
    }

    /// `gerar` só começa se a chave for nova, e precisa concluí-la junto com o que salvar.
    pub async fn executar(
        &self,
        requisicao: RequisicaoIdempotente,
        gerar: impl Future<Output = Result<RoadmapId, ErroAplicacao>>,
    ) -> Result<RoadmapId, ErroAplicacao> {
        let gerar = self.gerar_se_livre(requisicao.usuario_id, gerar);
        let id = self.operacao_unica.executar(requisicao, gerar).await?;
        Ok(RoadmapId::from(id))
    }

    async fn gerar_se_livre(
        &self,
        usuario_id: UsuarioId,
        gerar: impl Future<Output = Result<RoadmapId, ErroAplicacao>>,
    ) -> Result<Uuid, ErroAplicacao> {
        let Some(_vaga) = self.em_andamento.ocupar(usuario_id) else {
            return Err(ErroAplicacao::GeracaoEmAndamento);
        };
        Ok(gerar.await?.para_uuid())
    }
}
