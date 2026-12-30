use application::skills::portas::FaseDoRoadmap;
use axum::Json;
use axum::extract::State;

use super::respostas::{RespostaResumoDasSkills, RespostaSkill};
use crate::endpoints::resposta_paginada::RespostaPaginada;
use crate::endpoints::roadmaps::caminho::CaminhoDaFase;
use crate::erros::{CorpoErro, ErroApi};
use crate::estado_app::EstadoApp;
use crate::extratores::paginacao::Paginacao;
use crate::extratores::usuario_autenticado::UsuarioAutenticado;

#[utoipa::path(
    get,
    path = "/roadmaps/{id}/phases/{fase_id}/skills",
    tag = "skills",
    params(("id" = Uuid, Path), ("fase_id" = Uuid, Path), ("page" = Option<u32>, Query), ("pageSize" = Option<u32>, Query)),
    responses((status = 200, body = RespostaPaginada<RespostaSkill>), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn listar(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    caminho: CaminhoDaFase,
    Paginacao(pagina): Paginacao,
) -> Result<Json<RespostaPaginada<RespostaSkill>>, ErroApi> {
    let resultado = estado
        .skills
        .listar
        .executar(usuario.id, ler_fase(caminho), pagina)
        .await?;

    Ok(Json(RespostaPaginada::montar(resultado)))
}

#[utoipa::path(
    get,
    path = "/roadmaps/{id}/phases/{fase_id}/skills/summary",
    tag = "skills",
    params(("id" = Uuid, Path), ("fase_id" = Uuid, Path)),
    responses((status = 200, body = RespostaResumoDasSkills), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn resumir(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    caminho: CaminhoDaFase,
) -> Result<Json<RespostaResumoDasSkills>, ErroApi> {
    let resumo = estado
        .skills
        .resumir
        .executar(usuario.id, ler_fase(caminho))
        .await?;

    Ok(Json(resumo.into()))
}

fn ler_fase(caminho: CaminhoDaFase) -> FaseDoRoadmap {
    FaseDoRoadmap {
        roadmap_id: caminho.roadmap_id,
        fase_id: caminho.fase_id,
    }
}
