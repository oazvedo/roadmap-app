use application::compartilhado::ErroRepositorio;
use application::roadmaps::portas::{RepositorioTrilha, TrilhaAberta};
use async_trait::async_trait;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::roadmaps::{
    AutorFase, EdicaoFase, FaseDaTrilha, FaseId, RoadmapId, StatusFase, StatusRoadmap, StatusTarefa,
    TarefaDaTrilha, TarefaId, Trilha,
};
use sqlx::{PgPool, Postgres, Transaction};
use time::OffsetDateTime;

use super::conteudo_da_fase;
use super::erro::converter_erro;
use super::repositorio_roadmaps_postgres::{concluir_chave, converter_posicao};

/// Acima do máximo de fases de um roadmap.
const DESLOCAMENTO_TEMPORARIO: usize = 100;

type Transacao = Transaction<'static, Postgres>;

pub struct RepositorioTrilhaPostgres {
    pool: PgPool,
}

impl RepositorioTrilhaPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RepositorioTrilha for RepositorioTrilhaPostgres {
    async fn abrir(
        &self,
        usuario_id: UsuarioId,
        roadmap_id: RoadmapId,
    ) -> Result<Option<Box<dyn TrilhaAberta>>, ErroRepositorio> {
        let mut transacao = self.pool.begin().await.map_err(converter_erro)?;
        let status = sqlx::query_scalar!(
            "SELECT status FROM roadmaps WHERE id = $1 AND user_id = $2 FOR UPDATE",
            roadmap_id.para_uuid(),
            usuario_id.para_uuid(),
        )
        .fetch_optional(&mut *transacao)
        .await
        .map_err(converter_erro)?;
        let Some(status) = status else {
            return Ok(None);
        };
        let Some(status) = StatusRoadmap::de_texto(&status) else {
            return Err(status_desconhecido(&status));
        };
        let fases = buscar_fases(&mut transacao, roadmap_id).await?;

        Ok(Some(Box::new(TrilhaAbertaPostgres {
            transacao,
            usuario_id,
            roadmap_id,
            original: Trilha::new(status, fases),
        })))
    }
}

struct TrilhaAbertaPostgres {
    transacao: Transacao,
    usuario_id: UsuarioId,
    roadmap_id: RoadmapId,
    original: Trilha,
}

#[async_trait]
impl TrilhaAberta for TrilhaAbertaPostgres {
    fn trilha(&self) -> Trilha {
        self.original.clone()
    }

    async fn tem_outro_roadmap_ativo(&mut self) -> Result<bool, ErroRepositorio> {
        sqlx::query_scalar!(
            r#"SELECT EXISTS (
                SELECT 1 FROM roadmaps WHERE user_id = $1 AND id <> $2 AND status = 'active'
             ) AS "existe!""#,
            self.usuario_id.para_uuid(),
            self.roadmap_id.para_uuid(),
        )
        .fetch_one(&mut *self.transacao)
        .await
        .map_err(converter_erro)
    }

    async fn arquivar_outro_roadmap_ativo(&mut self, agora: OffsetDateTime) -> Result<(), ErroRepositorio> {
        sqlx::query!(
            "UPDATE roadmaps SET status = 'archived', updated_at = $3
             WHERE user_id = $1 AND id <> $2 AND status = 'active'",
            self.usuario_id.para_uuid(),
            self.roadmap_id.para_uuid(),
            agora,
        )
        .execute(&mut *self.transacao)
        .await
        .map_err(converter_erro)?;
        Ok(())
    }

    async fn fase_atualizada_em(&mut self, fase_id: FaseId) -> Result<OffsetDateTime, ErroRepositorio> {
        sqlx::query_scalar!(
            "SELECT updated_at FROM phases WHERE id = $1 AND roadmap_id = $2",
            fase_id.para_uuid(),
            self.roadmap_id.para_uuid(),
        )
        .fetch_one(&mut *self.transacao)
        .await
        .map_err(converter_erro)
    }

    async fn gravar_conteudo(
        &mut self,
        fase_id: FaseId,
        edicao: &EdicaoFase,
        autor: Option<AutorFase>,
        agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio> {
        conteudo_da_fase::gravar(&mut self.transacao, fase_id, edicao, autor, agora).await
    }

    async fn concluir_chave(&mut self, chave: ChaveIdempotencia) -> Result<(), ErroRepositorio> {
        let id = self.roadmap_id.para_uuid();
        concluir_chave(&mut self.transacao, self.usuario_id, id, chave).await
    }

    async fn salvar(
        mut self: Box<Self>,
        trilha: &Trilha,
        agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio> {
        if trilha.status() != self.original.status() {
            gravar_roadmap(&mut self.transacao, self.roadmap_id, trilha.status(), agora).await?;
        }
        if ids_das_fases(trilha) != ids_das_fases(&self.original) {
            gravar_ordem(&mut self.transacao, trilha).await?;
        }
        for depois in trilha.fases() {
            for antes in self.original.fases() {
                if antes.id == depois.id {
                    gravar_andamento(&mut self.transacao, antes, depois, agora).await?;
                }
            }
        }
        self.transacao.commit().await.map_err(converter_erro)
    }
}

async fn buscar_fases(
    transacao: &mut Transacao,
    roadmap_id: RoadmapId,
) -> Result<Vec<FaseDaTrilha>, ErroRepositorio> {
    let linhas = sqlx::query!(
        "SELECT id, status FROM phases WHERE roadmap_id = $1 ORDER BY order_index",
        roadmap_id.para_uuid(),
    )
    .fetch_all(&mut **transacao)
    .await
    .map_err(converter_erro)?;

    let mut fases = Vec::new();
    for linha in linhas {
        let Some(status) = StatusFase::de_texto(&linha.status) else {
            return Err(status_desconhecido(&linha.status));
        };
        let id = FaseId::from(linha.id);
        fases.push(FaseDaTrilha {
            id,
            status,
            tarefas: buscar_tarefas(transacao, id).await?,
        });
    }
    Ok(fases)
}

async fn buscar_tarefas(
    transacao: &mut Transacao,
    fase_id: FaseId,
) -> Result<Vec<TarefaDaTrilha>, ErroRepositorio> {
    let linhas = sqlx::query!(
        "SELECT id, status, is_required FROM tasks WHERE phase_id = $1 ORDER BY order_index",
        fase_id.para_uuid(),
    )
    .fetch_all(&mut **transacao)
    .await
    .map_err(converter_erro)?;

    let mut tarefas = Vec::new();
    for linha in linhas {
        let Some(status) = StatusTarefa::de_texto(&linha.status) else {
            return Err(status_desconhecido(&linha.status));
        };
        tarefas.push(TarefaDaTrilha {
            id: TarefaId::from(linha.id),
            status,
            obrigatoria: linha.is_required,
        });
    }
    Ok(tarefas)
}

fn ids_das_fases(trilha: &Trilha) -> Vec<FaseId> {
    trilha.fases().iter().map(|fase| fase.id).collect()
}

async fn gravar_ordem(transacao: &mut Transacao, trilha: &Trilha) -> Result<(), ErroRepositorio> {
    // Em duas passadas, para uma fase não ocupar a posição de outra que ainda não saiu do lugar.
    for deslocamento in [DESLOCAMENTO_TEMPORARIO, 0] {
        for (posicao, fase) in trilha.fases().iter().enumerate() {
            sqlx::query!(
                "UPDATE phases SET order_index = $2 WHERE id = $1",
                fase.id.para_uuid(),
                converter_posicao(deslocamento + posicao + 1)?,
            )
            .execute(&mut **transacao)
            .await
            .map_err(converter_erro)?;
        }
    }
    Ok(())
}

async fn gravar_andamento(
    transacao: &mut Transacao,
    antes: &FaseDaTrilha,
    depois: &FaseDaTrilha,
    agora: OffsetDateTime,
) -> Result<(), ErroRepositorio> {
    if antes.status != depois.status {
        gravar_fase(transacao, depois, agora).await?;
    }
    for (tarefa_antes, tarefa_depois) in antes.tarefas.iter().zip(&depois.tarefas) {
        if tarefa_antes.status != tarefa_depois.status {
            gravar_tarefa(transacao, tarefa_depois, agora).await?;
        }
    }
    Ok(())
}

async fn gravar_roadmap(
    transacao: &mut Transacao,
    roadmap_id: RoadmapId,
    status: StatusRoadmap,
    agora: OffsetDateTime,
) -> Result<(), ErroRepositorio> {
    sqlx::query!(
        "UPDATE roadmaps SET status = $2, updated_at = $3 WHERE id = $1",
        roadmap_id.para_uuid(),
        status.como_texto(),
        agora,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    Ok(())
}

async fn gravar_fase(
    transacao: &mut Transacao,
    fase: &FaseDaTrilha,
    agora: OffsetDateTime,
) -> Result<(), ErroRepositorio> {
    sqlx::query!(
        "UPDATE phases
         SET status = $2::text,
            accepted_at = CASE WHEN $2::text = 'accepted' THEN $3 ELSE accepted_at END,
            completed_at = CASE WHEN $2::text = 'completed' THEN $3 ELSE completed_at END,
            updated_at = $3
         WHERE id = $1",
        fase.id.para_uuid(),
        fase.status.como_texto(),
        agora,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    Ok(())
}

/// Reaberta, a tarefa perde a data de conclusão; dispensada, não ganha uma.
async fn gravar_tarefa(
    transacao: &mut Transacao,
    tarefa: &TarefaDaTrilha,
    agora: OffsetDateTime,
) -> Result<(), ErroRepositorio> {
    let concluida_em = (tarefa.status == StatusTarefa::Done).then_some(agora);
    sqlx::query!(
        "UPDATE tasks SET status = $2, completed_at = $3, updated_at = $4 WHERE id = $1",
        tarefa.id.para_uuid(),
        tarefa.status.como_texto(),
        concluida_em,
        agora,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    if tarefa.status == StatusTarefa::Done {
        resolver_bloqueio_da_tarefa(transacao, tarefa.id, agora).await?;
    }
    Ok(())
}

async fn resolver_bloqueio_da_tarefa(
    transacao: &mut Transacao,
    tarefa_id: TarefaId,
    agora: OffsetDateTime,
) -> Result<(), ErroRepositorio> {
    sqlx::query!(
        "UPDATE blockers SET status = 'resolved', resolved_at = $2
         WHERE task_id = $1 AND status = 'open'",
        tarefa_id.para_uuid(),
        agora,
    )
    .execute(&mut **transacao)
    .await
    .map_err(converter_erro)?;
    Ok(())
}

fn status_desconhecido(status: &str) -> ErroRepositorio {
    ErroRepositorio::Falha(format!("status desconhecido: {status}"))
}
