use application::compartilhado::{ErroRepositorio, RequisicaoPagina, ResultadoPaginado};
use application::skills::leitura::{SkillDaFase, TarefaLigada};
use application::skills::portas::{FaseDoRoadmap, RepositorioSkills};
use async_trait::async_trait;
use domain::compartilhado::UsuarioId;
use domain::roadmaps::StatusTarefa;
use domain::skills::{AvaliacaoSkill, OrigemStatusSkill, StatusSkill};
use sqlx::PgPool;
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

        let linhas = self.consultar(usuario_id, fase, pagina).await?;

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
}

impl RepositorioSkillsPostgres {
    async fn consultar(
        &self,
        usuario_id: UsuarioId,
        fase: FaseDoRoadmap,
        pagina: RequisicaoPagina,
    ) -> Result<Vec<LinhaSkill>, ErroRepositorio> {
        sqlx::query_as!(
            LinhaSkill,
            r#"SELECT s.id, s.name AS nome, s.kind AS tipo, s.category AS categoria, s.status,
                s.status_source AS origem, s.ai_suggested_status AS sugestao,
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
             ORDER BY s.kind, lower(s.name), s.id
             LIMIT $4 OFFSET $5"#,
            fase.fase_id.para_uuid(),
            fase.roadmap_id.para_uuid(),
            usuario_id.para_uuid(),
            i64::from(pagina.tamanho()),
            pagina.deslocamento(),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)
    }
}

fn para_skill(linha: LinhaSkill) -> Result<SkillDaFase, ErroRepositorio> {
    let mut tarefas = Vec::new();
    for (id, status) in linha.ids_das_tarefas.into_iter().zip(linha.status_das_tarefas) {
        let Some(status) = StatusTarefa::de_texto(&status) else {
            return Err(valor_desconhecido(&status));
        };
        tarefas.push(TarefaLigada { id, status });
    }
    Ok(SkillDaFase {
        id: linha.id,
        nome: linha.nome,
        tipo: linha.tipo,
        categoria: linha.categoria,
        avaliacao: ler_avaliacao(&linha.status, &linha.origem, linha.sugestao.as_deref())?,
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
