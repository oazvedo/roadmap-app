use std::sync::Arc;

use domain::compartilhado::UsuarioId;

use crate::compartilhado::{ErroAplicacao, RequisicaoPagina, ResultadoPaginado};
use crate::roadmaps::leitura::ResumoRoadmap;
use crate::roadmaps::portas::ConsultaRoadmaps;

pub struct ListarRoadmaps {
    consulta: Arc<dyn ConsultaRoadmaps>,
}

impl ListarRoadmaps {
    pub fn new(consulta: Arc<dyn ConsultaRoadmaps>) -> Self {
        Self { consulta }
    }

    pub async fn executar(
        &self,
        usuario_id: UsuarioId,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<ResumoRoadmap>, ErroAplicacao> {
        Ok(self.consulta.listar(usuario_id, pagina).await?)
    }
}
