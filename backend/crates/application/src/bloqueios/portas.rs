use async_trait::async_trait;
use domain::bloqueios::{BloqueioDetectado, BloqueioId, StatusBloqueio};
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::roadmaps::{TarefaDeConselho, TarefaId};
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use crate::bloqueios::leitura::{ContagensDoResumo, DetalhesBloqueio, MaterialDaAnalise, SaldoDaAnalise};
use crate::compartilhado::{ErroRepositorio, RequisicaoPagina, ResultadoPaginado};
use crate::roadmaps::leitura::DetalhesTarefa;

#[async_trait]
pub trait RepositorioBloqueios: Send + Sync {
    /// Abertos: da maior para a menor severidade, depois do mais novo. Resolvidos: do mais novo.
    async fn listar(
        &self,
        usuario_id: UsuarioId,
        status: StatusBloqueio,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<DetalhesBloqueio>, ErroRepositorio>;
    async fn buscar(
        &self,
        usuario_id: UsuarioId,
        bloqueio_id: BloqueioId,
    ) -> Result<Option<DetalhesBloqueio>, ErroRepositorio>;
    /// Só muda o bloqueio aberto desta pessoa; repetir não muda a data.
    async fn resolver(
        &self,
        usuario_id: UsuarioId,
        bloqueio_id: BloqueioId,
        agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio>;
    async fn contar(
        &self,
        usuario_id: UsuarioId,
        notas_desde: Date,
    ) -> Result<ContagensDoResumo, ErroRepositorio>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdicaoDeTarefa {
    /// Vale também para a sugestão que já tinha virado tarefa.
    Adicionada(Uuid),
    SemFaseAtual,
    FaseCheia,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemocaoDeTarefa {
    Removida,
    EmUso,
    /// Não existe, ou não veio deste bloqueio.
    Inexistente,
}

#[async_trait]
pub trait RepositorioTarefasDeConselho: Send + Sync {
    /// Põe a tarefa no fim da fase atual e conclui a chave na mesma transação.
    async fn adicionar(
        &self,
        (usuario_id, bloqueio_id): (UsuarioId, BloqueioId),
        tarefa: &TarefaDeConselho,
        chave: ChaveIdempotencia,
        agora: OffsetDateTime,
    ) -> Result<AdicaoDeTarefa, ErroRepositorio>;
    async fn buscar(
        &self,
        usuario_id: UsuarioId,
        tarefa_id: TarefaId,
    ) -> Result<Option<DetalhesTarefa>, ErroRepositorio>;
    async fn remover(
        &self,
        (usuario_id, bloqueio_id): (UsuarioId, BloqueioId),
        tarefa_id: TarefaId,
        agora: OffsetDateTime,
    ) -> Result<RemocaoDeTarefa, ErroRepositorio>;
}

#[async_trait]
pub trait RepositorioAnalises: Send + Sync {
    /// As notas do período e o que há em aberto na fase atual, só desta pessoa.
    async fn reunir_material(
        &self,
        usuario_id: UsuarioId,
        hoje: Date,
    ) -> Result<MaterialDaAnalise, ErroRepositorio>;
    /// Grava tudo e conclui a chave juntos. Atualiza o bloqueio aberto da mesma origem e ignora a
    /// origem que foi concluída ou excluída enquanto a IA respondia.
    async fn salvar(
        &self,
        usuario_id: UsuarioId,
        bloqueios: &[BloqueioDetectado],
        agora: OffsetDateTime,
        chave: ChaveIdempotencia,
    ) -> Result<SaldoDaAnalise, ErroRepositorio>;
}
