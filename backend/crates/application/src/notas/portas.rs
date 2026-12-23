use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::notas::{Nota, NotaId};
use domain::roadmaps::{ErroTrilha, TarefaId};

use crate::compartilhado::{ErroAplicacao, ErroRepositorio, RequisicaoPagina, ResultadoPaginado};
use crate::notas::leitura::DetalhesNota;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroAoSalvarNota {
    #[error("tarefa que não é desta pessoa")]
    TarefaNaoEncontrada,
    #[error("nota que não existe para esta pessoa")]
    NotaNaoEncontrada,
    #[error(transparent)]
    Repositorio(#[from] ErroRepositorio),
}

impl From<ErroAoSalvarNota> for ErroAplicacao {
    fn from(erro: ErroAoSalvarNota) -> Self {
        match erro {
            ErroAoSalvarNota::TarefaNaoEncontrada => ErroTrilha::TarefaNaoEncontrada.into(),
            ErroAoSalvarNota::NotaNaoEncontrada => ErroAplicacao::NotaNaoEncontrada,
            ErroAoSalvarNota::Repositorio(erro) => erro.into(),
        }
    }
}

#[async_trait]
pub trait RepositorioNotas: Send + Sync {
    /// Grava a nota, liga as tarefas e conclui a chave na mesma transação.
    async fn salvar(&self, nota: &Nota, chave: ChaveIdempotencia) -> Result<(), ErroAoSalvarNota>;
    /// Grava a edição e troca as tarefas ligadas na mesma transação.
    async fn atualizar(&self, nota: &Nota) -> Result<(), ErroAoSalvarNota>;
    /// Devolve `false` quando não havia nota desta pessoa para excluir.
    async fn excluir(&self, usuario_id: UsuarioId, nota_id: NotaId) -> Result<bool, ErroRepositorio>;
    async fn nota_e_de_outra_pessoa(
        &self,
        usuario_id: UsuarioId,
        nota_id: NotaId,
    ) -> Result<bool, ErroRepositorio>;
    async fn listar(
        &self,
        usuario_id: UsuarioId,
        tarefa_id: Option<TarefaId>,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<DetalhesNota>, ErroRepositorio>;
    async fn tarefa_e_do_usuario(
        &self,
        usuario_id: UsuarioId,
        tarefa_id: TarefaId,
    ) -> Result<bool, ErroRepositorio>;
    async fn buscar(
        &self,
        usuario_id: UsuarioId,
        nota_id: NotaId,
    ) -> Result<Option<DetalhesNota>, ErroRepositorio>;
}
