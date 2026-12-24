use application::compartilhado::{ErroRepositorio, RequisicaoPagina, ResultadoPaginado};
use application::roadmaps::leitura::*;
use application::roadmaps::portas::ConsultaRoadmaps;
use async_trait::async_trait;
use domain::compartilhado::UsuarioId;
use domain::roadmaps::RoadmapId;
use sqlx::PgPool;
use sqlx::types::Json;
use uuid::Uuid;

use super::erro::converter_erro;

pub struct ConsultaRoadmapsPostgres {
    pool: PgPool,
}

impl ConsultaRoadmapsPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn buscar_fases(&self, roadmap_id: Uuid) -> Result<Vec<DetalhesFase>, ErroRepositorio> {
        let linhas = sqlx::query!(
            r#"SELECT id, order_index, title, objective, topics AS "topics: Json<Vec<String>>",
                estimated_weeks, status, updated_at
             FROM phases
             WHERE roadmap_id = $1
             ORDER BY order_index"#,
            roadmap_id,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)?;

        let mut fases = Vec::new();
        for linha in linhas {
            fases.push(DetalhesFase {
                tarefas: self.buscar_tarefas(linha.id).await?,
                skills: self.buscar_skills(linha.id).await?,
                id: linha.id,
                ordem: linha.order_index,
                titulo: linha.title,
                objetivo: linha.objective,
                topicos: linha.topics.0,
                semanas_estimadas: linha.estimated_weeks,
                status: linha.status,
                atualizada_em: linha.updated_at,
            });
        }
        Ok(fases)
    }

    async fn buscar_tarefas(&self, fase_id: Uuid) -> Result<Vec<DetalhesTarefa>, ErroRepositorio> {
        sqlx::query_as!(
            DetalhesTarefa,
            "SELECT id, title AS titulo, type AS tipo, is_required AS obrigatoria, status,
                NULLIF(origin, 'roadmap') AS origem
             FROM tasks
             WHERE phase_id = $1
             ORDER BY order_index",
            fase_id,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)
    }

    async fn buscar_skills(&self, fase_id: Uuid) -> Result<Vec<DetalhesSkill>, ErroRepositorio> {
        sqlx::query_as!(
            DetalhesSkill,
            r#"SELECT s.id, s.name AS nome, s.kind AS tipo, s.category AS categoria, s.status,
                ARRAY(
                    SELECT t.id
                    FROM skill_tasks st
                    JOIN tasks t ON t.id = st.task_id
                    WHERE st.skill_id = s.id
                    ORDER BY t.order_index
                ) AS "tarefas!"
             FROM skills s
             WHERE s.phase_id = $1
             ORDER BY s.kind, lower(s.name)"#,
            fase_id,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)
    }
}

#[async_trait]
impl ConsultaRoadmaps for ConsultaRoadmapsPostgres {
    async fn listar(
        &self,
        usuario_id: UsuarioId,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<ResumoRoadmap>, ErroRepositorio> {
        let total = sqlx::query_scalar!(
            r#"SELECT count(*) AS "total!" FROM roadmaps WHERE user_id = $1"#,
            usuario_id.para_uuid(),
        )
        .fetch_one(&self.pool)
        .await
        .map_err(converter_erro)?;

        let itens = sqlx::query_as!(
            ResumoRoadmap,
            r#"SELECT r.id, r.current_job_role AS cargo_atual, r.target_role AS cargo_alvo, r.status,
                (SELECT count(*) FROM phases p WHERE p.roadmap_id = r.id) AS "total_de_fases!",
                r.created_at AS criado_em
             FROM roadmaps r
             WHERE r.user_id = $1
             ORDER BY r.created_at DESC, r.id DESC
             LIMIT $2 OFFSET $3"#,
            usuario_id.para_uuid(),
            i64::from(pagina.tamanho()),
            pagina.deslocamento(),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)?;

        Ok(ResultadoPaginado {
            itens,
            requisicao: pagina,
            total_de_itens: total.unsigned_abs(),
        })
    }

    async fn buscar(
        &self,
        usuario_id: UsuarioId,
        roadmap_id: RoadmapId,
    ) -> Result<Option<DetalhesRoadmap>, ErroRepositorio> {
        let linha = sqlx::query!(
            r#"SELECT id, current_job_role, target_role, experience_years,
                current_stack AS "current_stack: Json<Vec<String>>", weekly_hours, target_date,
                goals, status, created_at
             FROM roadmaps
             WHERE id = $1 AND user_id = $2"#,
            roadmap_id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(converter_erro)?;
        let Some(linha) = linha else {
            return Ok(None);
        };

        Ok(Some(DetalhesRoadmap {
            id: linha.id,
            cargo_atual: linha.current_job_role,
            cargo_alvo: linha.target_role,
            anos_experiencia: linha.experience_years,
            stack: linha.current_stack.map(|stack| stack.0).unwrap_or_default(),
            horas_por_semana: linha.weekly_hours,
            prazo: linha.target_date,
            objetivos: linha.goals,
            status: linha.status,
            criado_em: linha.created_at,
            fases: self.buscar_fases(linha.id).await?,
        }))
    }
}
