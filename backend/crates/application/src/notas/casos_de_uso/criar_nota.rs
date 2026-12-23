use std::sync::Arc;

use domain::notas::{ConteudoNota, Nota, NotaId};
use domain::roadmaps::TarefaId;
use time::Date;
use uuid::Uuid;

use crate::compartilhado::{ErroAplicacao, OperacaoUnica, Relogio, RequisicaoIdempotente};
use crate::notas::leitura::DetalhesNota;
use crate::notas::portas::RepositorioNotas;

pub struct EntradaCriarNota {
    pub conteudo: String,
    pub data: Date,
    pub tarefas: Vec<TarefaId>,
}

pub struct CriarNota {
    notas: Arc<dyn RepositorioNotas>,
    operacao_unica: OperacaoUnica,
    relogio: Arc<dyn Relogio>,
}

impl CriarNota {
    pub fn new(
        notas: Arc<dyn RepositorioNotas>,
        operacao_unica: OperacaoUnica,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            notas,
            operacao_unica,
            relogio,
        }
    }

    pub async fn executar(
        &self,
        requisicao: RequisicaoIdempotente,
        entrada: EntradaCriarNota,
    ) -> Result<DetalhesNota, ErroAplicacao> {
        let usuario_id = requisicao.usuario_id;
        let salvar = self.salvar_nova(&requisicao, entrada);
        let id = self.operacao_unica.executar(requisicao.clone(), salvar).await?;
        let nota = self.notas.buscar(usuario_id, NotaId::from(id)).await?;
        match nota {
            Some(nota) => Ok(nota),
            None => Err(ErroAplicacao::NotaNaoEncontrada),
        }
    }

    async fn salvar_nova(
        &self,
        requisicao: &RequisicaoIdempotente,
        entrada: EntradaCriarNota,
    ) -> Result<Uuid, ErroAplicacao> {
        let conteudo = ConteudoNota::new(&entrada.conteudo)?;
        let agora = self.relogio.agora();
        let mut nota = Nota::nova(requisicao.usuario_id, conteudo, entrada.data, agora)?;
        nota.ligar_tarefas(&entrada.tarefas);
        self.notas.salvar(&nota, requisicao.chave).await?;
        Ok(nota.id().para_uuid())
    }
}
