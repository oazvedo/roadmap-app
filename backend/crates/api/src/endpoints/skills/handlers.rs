use application::compartilhado::ErroAplicacao;
use application::skills::portas::FaseDoRoadmap;
use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use domain::roadmaps::SkillId;
use domain::skills::StatusSkill;
use uuid::Uuid;

use super::requisicoes::RequisicaoStatusSkill;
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

#[utoipa::path(
    put,
    path = "/skills/{id}/status",
    tag = "skills",
    params(("id" = Uuid, Path)),
    request_body = RequisicaoStatusSkill,
    responses((status = 200, body = RespostaSkill), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn mudar_status(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    id: Result<Path<Uuid>, PathRejection>,
    corpo: Result<Json<RequisicaoStatusSkill>, JsonRejection>,
) -> Result<Json<RespostaSkill>, ErroApi> {
    let id = ler_id(id)?;
    let Json(requisicao) = corpo?;
    let Some(status) = StatusSkill::de_texto(&requisicao.status) else {
        return Err(ErroApi::CorpoInvalido);
    };
    let skill = estado
        .skills
        .mudar_status
        .executar(usuario.id, id, status)
        .await?;

    Ok(Json(skill.into()))
}

#[utoipa::path(
    delete,
    path = "/skills/{id}/status",
    tag = "skills",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = RespostaSkill), (status = "4XX", body = CorpoErro)),
    security(("cookie_de_sessao" = []))
)]
pub async fn desfazer_status(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<RespostaSkill>, ErroApi> {
    let id = ler_id(id)?;
    let skill = estado.skills.desfazer_status.executar(usuario.id, id).await?;

    Ok(Json(skill.into()))
}

fn ler_id(id: Result<Path<Uuid>, PathRejection>) -> Result<SkillId, ErroApi> {
    let Ok(Path(id)) = id else {
        return Err(ErroAplicacao::SkillNaoEncontrada.into());
    };
    Ok(SkillId::from(id))
}

fn ler_fase(caminho: CaminhoDaFase) -> FaseDoRoadmap {
    FaseDoRoadmap {
        roadmap_id: caminho.roadmap_id,
        fase_id: caminho.fase_id,
    }
}
