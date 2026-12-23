use std::sync::Arc;

use domain::bloqueios::{CondicoesDaAnalise, inicio_do_periodo};
use domain::compartilhado::UsuarioId;
use domain::ia::StatusConfigLlm;

use crate::bloqueios::leitura::ResumoDosBloqueios;
use crate::bloqueios::portas::RepositorioBloqueios;
use crate::compartilhado::{ErroAplicacao, Relogio};
use crate::ia::portas::RepositorioConfigsLlm;

pub struct ResumirBloqueios {
    bloqueios: Arc<dyn RepositorioBloqueios>,
    configs: Arc<dyn RepositorioConfigsLlm>,
    relogio: Arc<dyn Relogio>,
}

impl ResumirBloqueios {
    pub fn new(
        bloqueios: Arc<dyn RepositorioBloqueios>,
        configs: Arc<dyn RepositorioConfigsLlm>,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self {
            bloqueios,
            configs,
            relogio,
        }
    }

    pub async fn executar(&self, usuario_id: UsuarioId) -> Result<ResumoDosBloqueios, ErroAplicacao> {
        let desde = inicio_do_periodo(self.relogio.agora().date());
        let contagens = self.bloqueios.contar(usuario_id, desde).await?;
        let condicoes = CondicoesDaAnalise {
            notas_no_periodo: contagens.notas_no_periodo,
            tem_fase_atual: contagens.tarefas_da_fase_atual.is_some(),
            tem_chave_de_ia: self.tem_chave_de_ia(usuario_id).await?,
        };

        Ok(ResumoDosBloqueios {
            motivo_para_nao_analisar: condicoes.motivo_para_nao_analisar(),
            contagens,
        })
    }

    /// A chave ainda não testada vale; só a recusada pelo provedor não.
    async fn tem_chave_de_ia(&self, usuario_id: UsuarioId) -> Result<bool, ErroAplicacao> {
        match self.configs.buscar(usuario_id).await? {
            Some(config) => Ok(config.status() != StatusConfigLlm::Invalid),
            None => Ok(false),
        }
    }
}
