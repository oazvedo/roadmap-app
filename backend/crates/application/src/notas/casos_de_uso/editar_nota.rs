use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::notas::{ConteudoNota, Nota, NotaId};

use crate::compartilhado::{ErroAplicacao, Relogio};
use crate::notas::casos_de_uso::EntradaNota;
use crate::notas::leitura::DetalhesNota;
use crate::notas::portas::RepositorioNotas;

pub struct EditarNota {
    notas: Arc<dyn RepositorioNotas>,
    relogio: Arc<dyn Relogio>,
}

impl EditarNota {
    pub fn new(notas: Arc<dyn RepositorioNotas>, relogio: Arc<dyn Relogio>) -> Self {
        Self { notas, relogio }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        nota_id: NotaId,
        entrada: EntradaNota,
    ) -> Result<DetalhesNota, ErroAplicacao> {
        let atual = self.buscar(usuario_id, nota_id).await?;
        let mut nota = Nota::restaurar(
            nota_id,
            usuario_id,
            ConteudoNota::new(&atual.conteudo)?,
            atual.data,
            atual.criada_em,
        );
        let conteudo = ConteudoNota::new(&entrada.conteudo)?;
        nota.editar(conteudo, entrada.data, &entrada.tarefas, self.relogio.agora())?;
        self.notas.atualizar(&nota).await?;
        self.buscar(usuario_id, nota_id).await
    }

    async fn buscar(&self, usuario_id: UsuarioId, nota_id: NotaId) -> Result<DetalhesNota, ErroAplicacao> {
        match self.notas.buscar(usuario_id, nota_id).await? {
            Some(nota) => Ok(nota),
            None => Err(ErroAplicacao::NotaNaoEncontrada),
        }
    }
}
