use application::bloqueios::leitura::{
    MaterialDaAnalise, NotaAnalisada, SaldoDaAnalise, SkillAnalisada, TarefaAnalisada,
};
use application::bloqueios::portas::RepositorioAnalises;
use application::compartilhado::ErroRepositorio;
use async_trait::async_trait;
use domain::bloqueios::{BloqueioDetectado, MAXIMO_DE_NOTAS_ANALISADAS, Origem, inicio_do_periodo};
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use sqlx::PgPool;
use sqlx::types::Json;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::erro::converter_erro;
use super::repositorio_roadmaps_postgres::{Transacao, concluir_chave_com};

pub struct RepositorioAnalisesPostgres {
    pool: PgPool,
}

impl RepositorioAnalisesPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RepositorioAnalises for RepositorioAnalisesPostgres {
    async fn reunir_material(
        &self,
        usuario_id: UsuarioId,
        hoje: Date,
    ) -> Result<MaterialDaAnalise, ErroRepositorio> {
        Ok(MaterialDaAnalise {
            tarefas: self.tarefas_abertas(usuario_id, hoje).await?,
            skills: self.skills_a_dominar(usuario_id).await?,
            notas: self.notas_do_periodo(usuario_id, hoje).await?,
        })
    }

    async fn salvar(
        &self,
        usuario_id: UsuarioId,
        bloqueios: &[BloqueioDetectado],
        agora: OffsetDateTime,
        chave: ChaveIdempotencia,
    ) -> Result<SaldoDaAnalise, ErroRepositorio> {
        let mut transacao = self.pool.begin().await.map_err(converter_erro)?;
        // Trava o roadmap para uma tarefa não ser concluída no meio da gravação.
        let roadmap_id = sqlx::query_scalar!(
            "SELECT id FROM roadmaps WHERE user_id = $1 AND status = 'active' FOR UPDATE",
            usuario_id.para_uuid(),
        )
        .fetch_optional(&mut *transacao)
        .await
        .map_err(converter_erro)?;

        let mut saldo = SaldoDaAnalise::default();
        if let Some(roadmap_id) = roadmap_id {
            let destino = Destino {
                usuario_id: usuario_id.para_uuid(),
                roadmap_id,
                agora,
            };
            for bloqueio in bloqueios {
                match gravar(&mut transacao, &destino, bloqueio).await? {
                    Some(true) => saldo.abertos += 1,
                    Some(false) => saldo.atualizados += 1,
                    None => {}
                }
            }
        }
        concluir_chave_com(&mut transacao, usuario_id, saldo.para_resposta(), chave).await?;
        transacao.commit().await.map_err(converter_erro)?;
        Ok(saldo)
    }
}

impl RepositorioAnalisesPostgres {
    /// A fase atual é a primeira não concluída, e só vale se já foi aceita. A tarefa em andamento
    /// avança quando muda ou ganha uma nota ligada a ela.
    async fn tarefas_abertas(
        &self,
        usuario_id: UsuarioId,
        hoje: Date,
    ) -> Result<Vec<TarefaAnalisada>, ErroRepositorio> {
        let linhas = sqlx::query!(
            r#"WITH fase AS (
                SELECT p.id, p.status FROM roadmaps r
                JOIN phases p ON p.roadmap_id = r.id
                WHERE r.user_id = $1 AND r.status = 'active' AND p.status <> 'completed'
                ORDER BY p.order_index LIMIT 1
             )
             SELECT t.id, t.title, t.status,
                CASE WHEN t.status = 'in_progress' THEN
                    $2::date - GREATEST(
                        (t.updated_at AT TIME ZONE 'UTC')::date,
                        (SELECT max(n.note_date) FROM note_tasks nt
                         JOIN notes n ON n.id = nt.note_id
                         WHERE nt.task_id = t.id AND n.user_id = $1))
                END AS dias_sem_avanco
             FROM fase
             JOIN tasks t ON t.phase_id = fase.id
             WHERE fase.status IN ('accepted', 'in_progress') AND t.status IN ('todo', 'in_progress')
             ORDER BY t.order_index"#,
            usuario_id.para_uuid(),
            hoje,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)?;

        let mut tarefas = Vec::new();
        for linha in linhas {
            tarefas.push(TarefaAnalisada {
                id: linha.id,
                titulo: linha.title,
                status: linha.status,
                dias_sem_avanco: linha.dias_sem_avanco.map(i64::from),
            });
        }
        Ok(tarefas)
    }

    async fn skills_a_dominar(&self, usuario_id: UsuarioId) -> Result<Vec<SkillAnalisada>, ErroRepositorio> {
        sqlx::query_as!(
            SkillAnalisada,
            r#"WITH fase AS (
                SELECT p.id, p.status FROM roadmaps r
                JOIN phases p ON p.roadmap_id = r.id
                WHERE r.user_id = $1 AND r.status = 'active' AND p.status <> 'completed'
                ORDER BY p.order_index LIMIT 1
             )
             SELECT s.id, s.name AS nome
             FROM fase
             JOIN skills s ON s.phase_id = fase.id
             WHERE fase.status IN ('accepted', 'in_progress') AND s.status <> 'mastered'
             ORDER BY s.created_at, s.name"#,
            usuario_id.para_uuid(),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)
    }

    async fn notas_do_periodo(
        &self,
        usuario_id: UsuarioId,
        hoje: Date,
    ) -> Result<Vec<NotaAnalisada>, ErroRepositorio> {
        sqlx::query_as!(
            NotaAnalisada,
            r#"SELECT n.id, n.note_date AS data, n.content AS conteudo,
                ARRAY(SELECT task_id FROM note_tasks WHERE note_id = n.id) AS "tarefas!"
             FROM notes n
             WHERE n.user_id = $1 AND n.note_date >= $2
             ORDER BY n.note_date DESC, n.created_at DESC, n.id DESC
             LIMIT $3"#,
            usuario_id.para_uuid(),
            inicio_do_periodo(hoje),
            MAXIMO_DE_NOTAS_ANALISADAS,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)
    }
}

struct Destino {
    usuario_id: Uuid,
    roadmap_id: Uuid,
    agora: OffsetDateTime,
}

/// `Some(true)` para um bloqueio novo, `Some(false)` para o aberto que foi atualizado e `None`
/// quando a origem já não está em aberto.
async fn gravar(
    transacao: &mut Transacao<'_>,
    destino: &Destino,
    bloqueio: &BloqueioDetectado,
) -> Result<Option<bool>, ErroRepositorio> {
    let resultado = match bloqueio.origem {
        Origem::Tarefa(tarefa_id) => gravar_na_tarefa(transacao, destino, tarefa_id, bloqueio).await,
        Origem::Skill(skill_id) => gravar_na_skill(transacao, destino, skill_id, bloqueio).await,
    };
    resultado.map_err(converter_erro)
}

async fn gravar_na_tarefa(
    transacao: &mut Transacao<'_>,
    destino: &Destino,
    tarefa_id: Uuid,
    bloqueio: &BloqueioDetectado,
) -> sqlx::Result<Option<bool>> {
    sqlx::query_scalar!(
        r#"INSERT INTO blockers (id, user_id, roadmap_id, task_id, severity, summary,
            evidence_note_ids, suggestions, detected_at)
         SELECT $1, $2, $3, t.id, $5, $6, $7, $8, $9
         FROM tasks t JOIN phases p ON p.id = t.phase_id
         WHERE t.id = $4 AND p.roadmap_id = $3 AND t.status IN ('todo', 'in_progress')
         ON CONFLICT (task_id) WHERE status = 'open' DO UPDATE
            SET severity = EXCLUDED.severity, summary = EXCLUDED.summary,
                evidence_note_ids = EXCLUDED.evidence_note_ids, suggestions = EXCLUDED.suggestions
         RETURNING (xmax = 0) AS "novo!""#,
        Uuid::new_v4(),
        destino.usuario_id,
        destino.roadmap_id,
        tarefa_id,
        bloqueio.severidade.como_texto(),
        bloqueio.resumo,
        Json(&bloqueio.notas) as _,
        Json(&bloqueio.sugestoes) as _,
        destino.agora,
    )
    .fetch_optional(&mut **transacao)
    .await
}

async fn gravar_na_skill(
    transacao: &mut Transacao<'_>,
    destino: &Destino,
    skill_id: Uuid,
    bloqueio: &BloqueioDetectado,
) -> sqlx::Result<Option<bool>> {
    sqlx::query_scalar!(
        r#"INSERT INTO blockers (id, user_id, roadmap_id, skill_id, severity, summary,
            evidence_note_ids, suggestions, detected_at)
         SELECT $1, $2, $3, s.id, $5, $6, $7, $8, $9
         FROM skills s JOIN phases p ON p.id = s.phase_id
         WHERE s.id = $4 AND p.roadmap_id = $3
         ON CONFLICT (skill_id) WHERE status = 'open' DO UPDATE
            SET severity = EXCLUDED.severity, summary = EXCLUDED.summary,
                evidence_note_ids = EXCLUDED.evidence_note_ids, suggestions = EXCLUDED.suggestions
         RETURNING (xmax = 0) AS "novo!""#,
        Uuid::new_v4(),
        destino.usuario_id,
        destino.roadmap_id,
        skill_id,
        bloqueio.severidade.como_texto(),
        bloqueio.resumo,
        Json(&bloqueio.notas) as _,
        Json(&bloqueio.sugestoes) as _,
        destino.agora,
    )
    .fetch_optional(&mut **transacao)
    .await
}
