use std::sync::Arc;

use domain::bloqueios::BloqueioId;
use domain::roadmaps::{ErroTrilha, TarefaDeConselho, TarefaId};
use uuid::Uuid;

use crate::bloqueios::portas::{AdicaoDeTarefa, RepositorioBloqueios, RepositorioTarefasDeConselho};
use crate::compartilhado::{ErroAplicacao, OperacaoUnica, Relogio, RequisicaoIdempotente};
use crate::roadmaps::leitura::DetalhesTarefa;

pub struct AdicionarSugestao {
    bloqueios: Arc<dyn RepositorioBloqueios>,
    tarefas: Arc<dyn RepositorioTarefasDeConselho>,
    operacao_unica: OperacaoUnica,
    relogio: Arc<dyn Relogio>,
}

impl AdicionarSugestao {
    pub fn new(
        bloqueios: Arc<dyn RepositorioBloqueios>,
        tarefas: Arc<dyn RepositorioTarefasDeConselho>,
        operacao_unica: OperacaoUnica,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            bloqueios,
            tarefas,
            operacao_unica,
            relogio,
        }
    }

    pub async fn executar(
        &self,
        requisicao: RequisicaoIdempotente,
        bloqueio_id: BloqueioId,
        sugestao: &str,
    ) -> Result<DetalhesTarefa, ErroAplicacao> {
        let usuario_id = requisicao.usuario_id;
        let adicionar = self.adicionar(&requisicao, bloqueio_id, sugestao);
        let id = self
            .operacao_unica
            .executar(requisicao.clone(), adicionar)
            .await?;
        match self.tarefas.buscar(usuario_id, TarefaId::from(id)).await? {
            Some(tarefa) => Ok(tarefa),
            None => Err(ErroTrilha::TarefaNaoEncontrada.into()),
        }
    }

    async fn adicionar(
        &self,
        requisicao: &RequisicaoIdempotente,
        bloqueio_id: BloqueioId,
        sugestao: &str,
    ) -> Result<Uuid, ErroAplicacao> {
        let usuario_id = requisicao.usuario_id;
        let Some(bloqueio) = self.bloqueios.buscar(usuario_id, bloqueio_id).await? else {
            return Err(ErroAplicacao::BloqueioNaoEncontrado);
        };
        if !bloqueio.sugestoes.iter().any(|item| item.texto == sugestao) {
            return Err(ErroAplicacao::SugestaoNaoEncontrada);
        }

        let tarefa = TarefaDeConselho::da_sugestao(sugestao);
        let agora = self.relogio.agora();
        let adicao = self
            .tarefas
            .adicionar((usuario_id, bloqueio_id), &tarefa, requisicao.chave, agora)
            .await?;
        match adicao {
            AdicaoDeTarefa::Adicionada(id) => Ok(id),
            AdicaoDeTarefa::SemFaseAtual => Err(ErroAplicacao::SemFaseAtual),
            AdicaoDeTarefa::FaseCheia => Err(ErroAplicacao::FaseCheia),
        }
    }
}
