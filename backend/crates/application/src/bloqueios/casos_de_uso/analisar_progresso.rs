use std::sync::Arc;

use domain::compartilhado::{ChaveIdempotencia, UsuarioId};

use super::{DetectarBloqueios, ResumirBloqueios};
use crate::bloqueios::leitura::SaldoDaAnalise;
use crate::bloqueios::portas::RepositorioAnalises;
use crate::compartilhado::{
    ErroAnalise, ErroAplicacao, OperacaoUnica, Relogio, RepositorioIdempotencia, RequisicaoIdempotente,
};
use crate::roadmaps::GeracoesEmAndamento;

pub struct DependenciasDaAnalise {
    pub analises: Arc<dyn RepositorioAnalises>,
    pub resumir: ResumirBloqueios,
    pub detectar: DetectarBloqueios,
    pub idempotencia: Arc<dyn RepositorioIdempotencia>,
    pub relogio: Arc<dyn Relogio>,
}

/// Uma análise por chave de idempotência e uma de cada vez por pessoa.
pub struct AnalisarProgresso {
    dependencias: DependenciasDaAnalise,
    operacao_unica: OperacaoUnica,
    em_andamento: GeracoesEmAndamento,
}

impl AnalisarProgresso {
    pub fn new(dependencias: DependenciasDaAnalise) -> Self {
        Self {
            operacao_unica: OperacaoUnica::new(
                dependencias.idempotencia.clone(),
                dependencias.relogio.clone(),
            ),
            em_andamento: GeracoesEmAndamento::default(),
            dependencias,
        }
    }

    pub async fn executar(&self, requisicao: RequisicaoIdempotente) -> Result<SaldoDaAnalise, ErroAplicacao> {
        let (usuario_id, chave) = (requisicao.usuario_id, requisicao.chave);
        let analisar = async {
            let Some(_vaga) = self.em_andamento.ocupar(usuario_id) else {
                return Err(ErroAnalise::EmAndamento.into());
            };
            Ok(self.analisar(usuario_id, chave).await?.para_resposta())
        };
        let resposta = self
            .operacao_unica
            .executar_com_resposta(requisicao, analisar)
            .await?;
        SaldoDaAnalise::de_resposta(&resposta)
            .ok_or_else(|| ErroAplicacao::Inesperado("resposta idempotente sem o saldo".to_string()))
    }

    async fn analisar(
        &self,
        usuario_id: UsuarioId,
        chave: ChaveIdempotencia,
    ) -> Result<SaldoDaAnalise, ErroAplicacao> {
        let resumo = self.dependencias.resumir.executar(usuario_id).await?;
        if let Some(motivo) = resumo.motivo_para_nao_analisar {
            return Err(ErroAnalise::SemCondicoes(motivo).into());
        }
        let hoje = self.dependencias.relogio.agora().date();
        let material = self
            .dependencias
            .analises
            .reunir_material(usuario_id, hoje)
            .await?;
        let detectar = &self.dependencias.detectar;
        let detectados = detectar.executar(usuario_id, &material, hoje).await?;

        let agora = self.dependencias.relogio.agora();
        let analises = &self.dependencias.analises;
        Ok(analises.salvar(usuario_id, &detectados, agora, chave).await?)
    }
}
