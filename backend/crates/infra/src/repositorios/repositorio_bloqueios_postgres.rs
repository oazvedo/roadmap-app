use application::bloqueios::leitura::{
    ContagensDoResumo, DetalhesBloqueio, Evidencia, OrigemDoBloqueio, Sugestao,
};
use application::bloqueios::portas::RepositorioBloqueios;
use application::compartilhado::{ErroRepositorio, RequisicaoPagina, ResultadoPaginado};
use async_trait::async_trait;
use domain::bloqueios::{BloqueioId, StatusBloqueio, trecho_da_nota};
use domain::compartilhado::UsuarioId;
use domain::roadmaps::{StatusTarefa, pode_desfazer, texto_de_origem};
use sqlx::PgPool;
use sqlx::types::Json;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::erro::converter_erro;

pub struct RepositorioBloqueiosPostgres {
    pool: PgPool,
}

impl RepositorioBloqueiosPostgres {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

struct LinhaBloqueio {
    id: Uuid,
    severidade: String,
    status: String,
    resumo: String,
    tarefa_id: Option<Uuid>,
    skill_id: Option<Uuid>,
    nome_da_origem: String,
    sugestoes: Json<Vec<String>>,
    detectado_em: OffsetDateTime,
    resolvido_em: Option<OffsetDateTime>,
}

#[async_trait]
impl RepositorioBloqueios for RepositorioBloqueiosPostgres {
    async fn listar(
        &self,
        usuario_id: UsuarioId,
        status: StatusBloqueio,
        pagina: RequisicaoPagina,
    ) -> Result<ResultadoPaginado<DetalhesBloqueio>, ErroRepositorio> {
        let total = sqlx::query_scalar!(
            r#"SELECT count(*) AS "total!" FROM blockers WHERE user_id = $1 AND status = $2"#,
            usuario_id.para_uuid(),
            status.como_texto(),
        )
        .fetch_one(&self.pool)
        .await
        .map_err(converter_erro)?;

        let linhas = self.consultar(usuario_id, (Some(status), None), pagina).await?;

        let mut itens = self.completar_com_evidencias(usuario_id, linhas).await?;
        self.marcar_sugestoes_nas_tarefas(&mut itens).await?;

        Ok(ResultadoPaginado {
            itens,
            requisicao: pagina,
            total_de_itens: total.unsigned_abs(),
        })
    }

    async fn buscar(
        &self,
        usuario_id: UsuarioId,
        bloqueio_id: BloqueioId,
    ) -> Result<Option<DetalhesBloqueio>, ErroRepositorio> {
        let primeira = RequisicaoPagina::primeiro();
        let linhas = self
            .consultar(usuario_id, (None, Some(bloqueio_id)), primeira)
            .await?;
        let mut bloqueios = self.completar_com_evidencias(usuario_id, linhas).await?;
        self.marcar_sugestoes_nas_tarefas(&mut bloqueios).await?;
        Ok(bloqueios.pop())
    }

    async fn resolver(
        &self,
        usuario_id: UsuarioId,
        bloqueio_id: BloqueioId,
        agora: OffsetDateTime,
    ) -> Result<(), ErroRepositorio> {
        sqlx::query!(
            "UPDATE blockers SET status = 'resolved', resolved_at = $3
             WHERE id = $1 AND user_id = $2 AND status = 'open'",
            bloqueio_id.para_uuid(),
            usuario_id.para_uuid(),
            agora,
        )
        .execute(&self.pool)
        .await
        .map_err(converter_erro)?;
        Ok(())
    }

    async fn contar(
        &self,
        usuario_id: UsuarioId,
        notas_desde: Date,
    ) -> Result<ContagensDoResumo, ErroRepositorio> {
        // A fase atual é a primeira não concluída, e só vale se já foi aceita.
        let linha = sqlx::query!(
            r#"SELECT
                (SELECT count(*) FROM blockers WHERE user_id = $1 AND status = 'open') AS "abertos!",
                (SELECT count(*) FROM blockers WHERE user_id = $1 AND status = 'resolved')
                    AS "resolvidos!",
                (SELECT count(*) FROM notes WHERE user_id = $1 AND note_date >= $2) AS "notas!",
                (SELECT CASE WHEN p.status IN ('accepted', 'in_progress')
                        THEN (SELECT count(*) FROM tasks WHERE phase_id = p.id) END
                 FROM roadmaps r
                 JOIN phases p ON p.roadmap_id = r.id
                 WHERE r.user_id = $1 AND r.status = 'active' AND p.status <> 'completed'
                 ORDER BY p.order_index
                 LIMIT 1) AS tarefas"#,
            usuario_id.para_uuid(),
            notas_desde,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(converter_erro)?;

        Ok(ContagensDoResumo {
            abertos: linha.abertos.unsigned_abs(),
            resolvidos: linha.resolvidos.unsigned_abs(),
            notas_no_periodo: linha.notas.unsigned_abs(),
            tarefas_da_fase_atual: linha.tarefas.map(i64::unsigned_abs),
        })
    }
}

impl RepositorioBloqueiosPostgres {
    async fn consultar(
        &self,
        usuario_id: UsuarioId,
        (status, bloqueio_id): (Option<StatusBloqueio>, Option<BloqueioId>),
        pagina: RequisicaoPagina,
    ) -> Result<Vec<LinhaBloqueio>, ErroRepositorio> {
        sqlx::query_as!(
            LinhaBloqueio,
            r#"SELECT b.id, b.severity AS severidade, b.status, b.summary AS resumo,
                b.task_id AS tarefa_id, b.skill_id,
                COALESCE(t.title, s.name) AS "nome_da_origem!",
                b.suggestions AS "sugestoes: Json<Vec<String>>",
                b.detected_at AS detectado_em, b.resolved_at AS resolvido_em
             FROM blockers b
             LEFT JOIN tasks t ON t.id = b.task_id
             LEFT JOIN skills s ON s.id = b.skill_id
             WHERE b.user_id = $1
                AND ($2::text IS NULL OR b.status = $2)
                AND ($3::uuid IS NULL OR b.id = $3)
             ORDER BY
                CASE WHEN b.status = 'open' THEN
                    CASE b.severity WHEN 'high' THEN 3 WHEN 'medium' THEN 2 ELSE 1 END
                END DESC,
                COALESCE(b.resolved_at, b.detected_at) DESC,
                b.id DESC
             LIMIT $4 OFFSET $5"#,
            usuario_id.para_uuid(),
            status.map(StatusBloqueio::como_texto),
            bloqueio_id.map(BloqueioId::para_uuid),
            i64::from(pagina.tamanho()),
            pagina.deslocamento(),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)
    }

    /// A nota excluída depois da análise some das evidências.
    async fn completar_com_evidencias(
        &self,
        usuario_id: UsuarioId,
        linhas: Vec<LinhaBloqueio>,
    ) -> Result<Vec<DetalhesBloqueio>, ErroRepositorio> {
        let mut bloqueios = Vec::new();
        let mut ids = Vec::new();
        for linha in linhas {
            ids.push(linha.id);
            bloqueios.push(para_detalhes(linha)?);
        }

        let notas = sqlx::query!(
            "SELECT b.id AS bloqueio_id, n.id, n.note_date, n.content
             FROM blockers b
             JOIN notes n ON n.user_id = b.user_id AND b.evidence_note_ids ? n.id::text
             WHERE b.id = ANY($1) AND b.user_id = $2
             ORDER BY n.note_date DESC, n.created_at DESC, n.id DESC",
            &ids,
            usuario_id.para_uuid(),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)?;

        for nota in notas {
            for bloqueio in &mut bloqueios {
                if bloqueio.id == nota.bloqueio_id {
                    bloqueio.evidencias.push(Evidencia {
                        nota_id: nota.id,
                        data: nota.note_date,
                        trecho: trecho_da_nota(&nota.content),
                    });
                }
            }
        }
        Ok(bloqueios)
    }

    async fn marcar_sugestoes_nas_tarefas(
        &self,
        bloqueios: &mut [DetalhesBloqueio],
    ) -> Result<(), ErroRepositorio> {
        let ids: Vec<Uuid> = bloqueios.iter().map(|bloqueio| bloqueio.id).collect();
        let tarefas = sqlx::query!(
            r#"SELECT id, origin_id AS "bloqueio_id!", origin_text AS "texto!", status,
                EXISTS (SELECT 1 FROM note_tasks WHERE task_id = tasks.id) AS "tem_notas!"
             FROM tasks
             WHERE origin = 'blocker' AND origin_id = ANY($1)"#,
            &ids,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(converter_erro)?;

        for tarefa in tarefas {
            let Some(status) = StatusTarefa::de_texto(&tarefa.status) else {
                return Err(ErroRepositorio::Falha(
                    "status de tarefa desconhecido".to_string(),
                ));
            };
            for bloqueio in &mut *bloqueios {
                if bloqueio.id != tarefa.bloqueio_id {
                    continue;
                }
                for sugestao in &mut bloqueio.sugestoes {
                    if texto_de_origem(&sugestao.texto) == tarefa.texto {
                        sugestao.tarefa_id = Some(tarefa.id);
                        sugestao.removivel = pode_desfazer(status, tarefa.tem_notas);
                    }
                }
            }
        }
        Ok(())
    }
}

fn para_detalhes(linha: LinhaBloqueio) -> Result<DetalhesBloqueio, ErroRepositorio> {
    let (tipo, origem_id) = match (linha.tarefa_id, linha.skill_id) {
        (Some(id), None) => ("task", id),
        (None, Some(id)) => ("skill", id),
        _ => {
            return Err(ErroRepositorio::Falha(
                "bloqueio sem uma origem única".to_string(),
            ));
        }
    };
    Ok(DetalhesBloqueio {
        id: linha.id,
        severidade: linha.severidade,
        status: linha.status,
        resumo: linha.resumo,
        origem: OrigemDoBloqueio {
            tipo: tipo.to_string(),
            id: origem_id,
            nome: linha.nome_da_origem,
        },
        evidencias: Vec::new(),
        sugestoes: montar_sugestoes(linha.sugestoes.0),
        detectado_em: linha.detectado_em,
        resolvido_em: linha.resolvido_em,
    })
}

fn montar_sugestoes(textos: Vec<String>) -> Vec<Sugestao> {
    let mut sugestoes = Vec::new();
    for texto in textos {
        sugestoes.push(Sugestao {
            texto,
            tarefa_id: None,
            removivel: false,
        });
    }
    sugestoes
}
