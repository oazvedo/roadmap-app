use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::notas::{Nota, NotaId};

use crate::compartilhado::{ErroRepositorio, RequisicaoPagina, ResultadoPaginado};
use crate::notas::leitura::DetalhesNota;

#[async_trait]
pub trait RepositorioNotas: Send + Sync {
    /// Grava a nota e conclui a chave na mesma transação, ligando-a ao roadmap ativo.
    async fn salvar(&self, nota: &Nota, chave: ChaveIdempotencia) -> Result<(), ErroRepositorio>;
    async fn listar(
        &self,
        usuario_id: UsuarioId,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<DetalhesNota>, ErroRepositorio>;
    async fn buscar(
        &self,
        usuario_id: UsuarioId,
        nota_id: NotaId,
    ) -> Result<Option<DetalhesNota>, ErroRepositorio>;
}
