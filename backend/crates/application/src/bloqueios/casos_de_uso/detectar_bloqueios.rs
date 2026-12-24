use std::sync::Arc;

use domain::bloqueios::BloqueioDetectado;
use domain::compartilhado::UsuarioId;
use time::Date;

use crate::bloqueios::leitura::MaterialDaAnalise;
use crate::bloqueios::{descrever_material, interpretar_bloqueios};
use crate::compartilhado::{ErroAnalise, ErroAplicacao};
use crate::roadmaps::{GeradorComTentativas, PedidoComTentativas, PromptLlm};

const FUNCIONALIDADE: &str = "blocker_detection";

/// Pede à IA os bloqueios do material, sem salvar nada.
pub struct DetectarBloqueios {
    gerador: Arc<GeradorComTentativas>,
    prompt: PromptLlm,
}

impl DetectarBloqueios {
    pub fn new(gerador: Arc<GeradorComTentativas>, prompt: PromptLlm) -> Self {
        Self { gerador, prompt }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        material: &MaterialDaAnalise,
        hoje: Date,
    ) -> Result<Vec<BloqueioDetectado>, ErroAplicacao> {
        let pedido = PedidoComTentativas {
            usuario_id,
            funcionalidade: FUNCIONALIDADE,
            prompt: &self.prompt,
            mensagem: descrever_material(material, hoje),
        };
        self.gerador
            .executar(pedido, |texto, _origem| interpretar_bloqueios(texto, material))
            .await
            .map_err(falha_da_analise)
    }
}

/// O gerador fala em roadmap quando a saída continua inválida.
fn falha_da_analise(erro: ErroAplicacao) -> ErroAplicacao {
    match erro {
        ErroAplicacao::GeracaoFalhou => ErroAnalise::Falhou.into(),
        outro => outro,
    }
}
