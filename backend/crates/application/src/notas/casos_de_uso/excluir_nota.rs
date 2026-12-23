use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::notas::NotaId;

use crate::compartilhado::ErroAplicacao;
use crate::notas::portas::RepositorioNotas;

pub struct ExcluirNota {
    notas: Arc<dyn RepositorioNotas>,
}

impl ExcluirNota {
    pub fn new(notas: Arc<dyn RepositorioNotas>) -> Self {
        Self { notas }
    }

    /// Repetir a exclusão dá certo; a nota de outra pessoa é recusada.
    pub async fn executar(&self, usuario_id: UsuarioId, nota_id: NotaId) -> Result<(), ErroAplicacao> {
        let excluiu = self.notas.excluir(usuario_id, nota_id).await?;
        if !excluiu && self.notas.nota_e_de_outra_pessoa(usuario_id, nota_id).await? {
            return Err(ErroAplicacao::NotaNaoEncontrada);
        }
        Ok(())
    }
}
