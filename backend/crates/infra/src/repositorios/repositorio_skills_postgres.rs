use application::compartilhado::{ErroRepositorio, RequisicaoPagina, ResultadoPaginado};
use application::skills::leitura::{SkillDaFase, TarefaLigada};
use application::skills::portas::{FaseDoRoadmap, RepositorioSkills, SkillAberta};
use async_trait::async_trait;
use domain::compartilhado::UsuarioId;
use domain::roadmaps::{FaseId, RoadmapId, SkillId, StatusFase, StatusRoadmap, StatusTarefa};
use domain::skills::{AvaliacaoSkill, HistoricoDaSkill, OrigemStatusSkill, StatusSkill};
use sqlx::{PgExecutor, PgPool, Postgres, Transaction};
use time::OffsetDateTime;
use uuid::Uuid;

use super::erro::converter_erro;

pub struct RepositorioSkillsPostgres {
    pool: PgPool,
}

impl RepositorioSkillsPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

struct LinhaSkill {
    id: Uuid,
    nome: String,
    tipo: String,
    categoria: Option<String>,
    status: String,
    origem: String,
    sugestao: Option<String>,
    status_anterior: Option<String>,
    origem_anterior: Option<String>,
    sugestao_anterior: Option<String>,
    ids_das_tarefas: Vec<Uuid>,
    status_das_tarefas: Vec<String>,
}

#[async_trait]
impl RepositorioSkills for RepositorioSkillsPostgres {
    async fn listar(
        &self,
        usuario_id: UsuarioId,
        fase: FaseDoRoadmap,
        pagina: RequisicaoPagina,
    ) -> Result<Option<ResultadoPaginado<SkillDaFase>>, ErroRepositorio> {
        let total = sqlx::query_scalar!(
            r#"SELECT count(s.id) AS "total!"
             FROM phases p
             JOIN roadmaps r ON r.id = p.roadmap_id
             LEFT JOIN skills s ON s.phase_id = p.id
             WHERE p.id = $1 AND r.id = $2 AND r.user_id = $3
             GROUP BY p.id"#,
            fase.fase_id.para_uuid(),
            fase.roadmap_id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(converter_erro)?;
        let Some(total) = total else {
            return Ok(None);
        };

        let linhas = consultar(&self.pool, usuario_id, (fase, None), pagina).await?;

        let mut itens = Vec::new();
        for linha in linhas {
            itens.push(para_skill(linha)?);
        }
        Ok(Some(ResultadoPaginado {
            itens,
            requisicao: pagina,
            total_de_itens: total.unsigned_abs(),
        }))
    }

    async fn status_da_fase(
        &self,
        usuario_id: UsuarioId,
        fase: FaseDoRoadmap,
    ) -> Result<Option<Vec<StatusSkill>>, ErroRepositorio> {
        let textos = sqlx::query_scalar!(
            r#"SELECT ARRAY(SELECT s.status::text FROM skills s WHERE s.phase_id = p.id) AS "status!"
             FROM phases p
             JOIN roadmaps r ON r.id = p.roadmap_id
             WHERE p.id = $1 AND r.id = $2 AND r.user_id = $3"#,
            fase.fase_id.para_uuid(),
            fase.roadmap_id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(converter_erro)?;
        let Some(textos) = textos else {
            return Ok(None);
        };

        let mut status = Vec::new();
        for texto in textos {
            status.push(ler_status(&texto)?);
        }
        Ok(Some(status))
    }

    async fn abrir(
        &self,
        usuario_id: UsuarioId,
        skill_id: SkillId,
    ) -> Result<Option<Box<dyn SkillAberta>>, ErroRepositorio> {
        let mut transacao = self.pool.begin().await.map_err(converter_erro)?;
        let dona = sqlx::query!(
            "SELECT p.id AS fase_id, p.status AS fase, r.id AS roadmap_id, r.status AS roadmap
             FROM skills s
             JOIN phases p ON p.id = s.phase_id
             JOIN roadmaps r ON r.id = p.roadmap_id
             WHERE s.id = $1 AND r.user_id = $2
             FOR UPDATE OF s",
            skill_id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .fetch_optional(&mut *transacao)
        .await
        .map_err(converter_erro)?;
        let Some(dona) = dona else {
            return Ok(None);
        };
        let Some(status_da_fase) = StatusFase::de_texto(&dona.fase) else {
            return Err(valor_desconhecido(&dona.fase));
        };
        let Some(status_do_roadmap) = StatusRoadmap::de_texto(&dona.roadmap) else {
            return Err(valor_desconhecido(&dona.roadmap));
        };

        let fase = FaseDoRoadmap {
            roadmap_id: RoadmapId::from(dona.roadmap_id),
            fase_id: FaseId::from(dona.fase_id),
        };
        let filtro = (fase, Some(skill_id));
        let pagina = RequisicaoPagina::primeiro();
        let mut linhas = consultar(&mut *transacao, usuario_id, filtro, pagina).await?;
        let Some(linha) = linhas.pop() else {
            return Ok(None);
        };

        Ok(Some(Box::new(SkillAbertaPostgres {
            transacao,
            situacao: (status_da_fase, status_do_roadmap),
            skill: para_skill(linha)?,
        })))
    }
}

struct SkillAbertaPostgres {
    transacao: Transaction<'static, Postgres>,
    situacao: (StatusFase, StatusRoadmap),
    skill: SkillDaFase,
}

#[async_trait]
impl SkillAberta for SkillAbertaPostgres {
    fn situacao(&self) -> (StatusFase, StatusRoadmap) {
        self.situacao
    }

    fn skill(&self) -> SkillDaFase {
        self.skill.clone()
    }

    async fn salvar(
        mut self: Box<Self>,
        historico: HistoricoDaSkill,
        agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio> {
        let HistoricoDaSkill { atual, anterior } = historico;
        sqlx::query!(
            "UPDATE skills SET status = $2, status_source = $3, ai_suggested_status = $4,
                previous_status = $5, previous_status_source = $6, previous_suggested_status = $7,
                updated_at = $8
             WHERE id = $1",
            self.skill.id,
            atual.status.como_texto(),
            atual.origem.como_texto(),
            atual.sugestao_da_ia.map(StatusSkill::como_texto),
            anterior.map(|avaliacao| avaliacao.status.como_texto()),
            anterior.map(|avaliacao| avaliacao.origem.como_texto()),
            anterior
                .and_then(|avaliacao| avaliacao.sugestao_da_ia)
                .map(StatusSkill::como_texto),
            agora,
        )
        .execute(&mut *self.transacao)
        .await
        .map_err(converter_erro)?;
        self.transacao.commit().await.map_err(converter_erro)
    }
}

async fn consultar<'e>(
    executor: impl PgExecutor<'e>,
    usuario_id: UsuarioId,
    (fase, skill_id): (FaseDoRoadmap, Option<SkillId>),
    pagina: RequisicaoPagina,
) -> Result<Vec<LinhaSkill>, ErroRepositorio> {
    sqlx::query_as!(
        LinhaSkill,
        r#"SELECT s.id, s.name AS nome, s.kind AS tipo, s.category AS categoria, s.status,
                s.status_source AS origem, s.ai_suggested_status AS sugestao,
                s.previous_status AS status_anterior, s.previous_status_source AS origem_anterior,
                s.previous_suggested_status AS sugestao_anterior,
                ARRAY(
                    SELECT t.id FROM skill_tasks st JOIN tasks t ON t.id = st.task_id
                    WHERE st.skill_id = s.id ORDER BY t.order_index, t.id
                ) AS "ids_das_tarefas!",
                ARRAY(
                    SELECT t.status::text FROM skill_tasks st JOIN tasks t ON t.id = st.task_id
                    WHERE st.skill_id = s.id ORDER BY t.order_index, t.id
                ) AS "status_das_tarefas!"
             FROM skills s
             JOIN phases p ON p.id = s.phase_id
             JOIN roadmaps r ON r.id = p.roadmap_id
             WHERE p.id = $1 AND r.id = $2 AND r.user_id = $3
                AND ($4::uuid IS NULL OR s.id = $4)
             ORDER BY s.kind, lower(s.name), s.id
             LIMIT $5 OFFSET $6"#,
        fase.fase_id.para_uuid(),
        fase.roadmap_id.para_uuid(),
        usuario_id.para_uuid(),
        skill_id.map(SkillId::para_uuid),
        i64::from(pagina.tamanho()),
        pagina.deslocamento(),
    )
    .fetch_all(executor)
    .await
    .map_err(converter_erro)
}

fn para_skill(linha: LinhaSkill) -> Result<SkillDaFase, ErroRepositorio> {
    let mut tarefas = Vec::new();
    for (id, status) in linha.ids_das_tarefas.into_iter().zip(linha.status_das_tarefas) {
        let Some(status) = StatusTarefa::de_texto(&status) else {
            return Err(valor_desconhecido(&status));
        };
        tarefas.push(TarefaLigada { id, status });
    }
    let atual = ler_avaliacao(&linha.status, &linha.origem, linha.sugestao.as_deref())?;
    let anterior = match (linha.status_anterior, linha.origem_anterior) {
        (Some(status), Some(origem)) => Some(ler_avaliacao(
            &status,
            &origem,
            linha.sugestao_anterior.as_deref(),
        )?),
        _ => None,
    };
    Ok(SkillDaFase {
        id: linha.id,
        nome: linha.nome,
        tipo: linha.tipo,
        categoria: linha.categoria,
        historico: HistoricoDaSkill { atual, anterior },
        tarefas,
    })
}

fn ler_avaliacao(
    status: &str,
    origem: &str,
    sugestao: Option<&str>,
) -> Result<AvaliacaoSkill, ErroRepositorio> {
    let Some(origem) = OrigemStatusSkill::de_texto(origem) else {
        return Err(valor_desconhecido(origem));
    };
    let sugestao_da_ia = match sugestao {
        Some(texto) => Some(ler_status(texto)?),
        None => None,
    };
    Ok(AvaliacaoSkill {
        status: ler_status(status)?,
        origem,
        sugestao_da_ia,
    })
}

fn ler_status(texto: &str) -> Result<StatusSkill, ErroRepositorio> {
    match StatusSkill::de_texto(texto) {
        Some(status) => Ok(status),
        None => Err(valor_desconhecido(texto)),
    }
}

fn valor_desconhecido(texto: &str) -> ErroRepositorio {
    ErroRepositorio::Falha(format!("valor desconhecido no banco: {texto}"))
}
