use application::compartilhado::ErroAplicacao;
use axum::Json;
use axum::extract::{FromRequestParts, Path};
use axum::http::request::Parts;
use domain::compartilhado::UsuarioId;
use domain::roadmaps::{ErroTrilha, FaseId, RoadmapId, TarefaId};
use uuid::Uuid;

use super::respostas::RespostaRoadmap;
use crate::erros::ErroApi;
use crate::estado_app::EstadoApp;

pub struct CaminhoDaFase {
    pub roadmap_id: RoadmapId,
    pub fase_id: FaseId,
}

pub struct CaminhoDaTarefa {
    pub roadmap_id: RoadmapId,
    pub tarefa_id: TarefaId,
}

impl<S: Send + Sync> FromRequestParts<S> for CaminhoDaFase {
    type Rejection = ErroApi;

    async fn from_request_parts(partes: &mut Parts, estado: &S) -> Result<Self, Self::Rejection> {
        match ler_ids(partes, estado).await {
            Some((roadmap, fase)) => Ok(Self {
                roadmap_id: RoadmapId::from(roadmap),
                fase_id: FaseId::from(fase),
            }),
            None => Err(ErroAplicacao::Trilha(ErroTrilha::FaseNaoEncontrada).into()),
        }
    }
}

impl<S: Send + Sync> FromRequestParts<S> for CaminhoDaTarefa {
    type Rejection = ErroApi;

    async fn from_request_parts(partes: &mut Parts, estado: &S) -> Result<Self, Self::Rejection> {
        match ler_ids(partes, estado).await {
            Some((roadmap, tarefa)) => Ok(Self {
                roadmap_id: RoadmapId::from(roadmap),
                tarefa_id: TarefaId::from(tarefa),
            }),
            None => Err(ErroAplicacao::Trilha(ErroTrilha::TarefaNaoEncontrada).into()),
        }
    }
}

/// `None` quando algum dos ids não é um UUID: para quem chama, é um item que não existe.
async fn ler_ids<S: Send + Sync>(partes: &mut Parts, estado: &S) -> Option<(Uuid, Uuid)> {
    match Path::<(Uuid, Uuid)>::from_request_parts(partes, estado).await {
        Ok(Path(ids)) => Some(ids),
        Err(_) => None,
    }
}

/// Toda mudança devolve o roadmap completo, para a trilha se atualizar de uma vez.
pub async fn responder_com_roadmap(
    estado: &EstadoApp,
    usuario_id: UsuarioId,
    roadmap_id: RoadmapId,
) -> Result<Json<RespostaRoadmap>, ErroApi> {
    let roadmap = estado.roadmaps.obter.executar(usuario_id, roadmap_id).await?;
    Ok(Json(roadmap.into()))
}
