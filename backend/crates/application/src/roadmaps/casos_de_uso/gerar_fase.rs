use std::sync::Arc;

use domain::compartilhado::UsuarioId;
use domain::roadmaps::{EdicaoFase, FaseId};
use serde_json::{Value, json};
use time::Date;

use crate::compartilhado::{ErroAplicacao, Relogio};
use crate::roadmaps::gerador_com_tentativas::{GeradorComTentativas, PedidoComTentativas, PromptLlm};
use crate::roadmaps::interpretar_fase;
use crate::roadmaps::leitura::{DetalhesFase, DetalhesRoadmap};

const FUNCIONALIDADE: &str = "phase_regeneration";

pub struct PedidoFase<'a> {
    pub usuario_id: UsuarioId,
    pub roadmap: &'a DetalhesRoadmap,
    pub fase_id: FaseId,
    pub instrucao: Option<&'a str>,
}

/// Pede à IA outra versão de uma fase, sem salvar nada.
pub struct GerarFase {
    gerador: Arc<GeradorComTentativas>,
    relogio: Arc<dyn Relogio>,
    prompt: PromptLlm,
}

impl GerarFase {
    pub fn new(gerador: Arc<GeradorComTentativas>, relogio: Arc<dyn Relogio>, prompt: PromptLlm) -> Self {
        Self {
            gerador,
            relogio,
            prompt,
        }
    }

    pub async fn executar(&self, pedido: PedidoFase<'_>) -> Result<EdicaoFase, ErroAplicacao> {
        let chamada = PedidoComTentativas {
            usuario_id: pedido.usuario_id,
            funcionalidade: FUNCIONALIDADE,
            prompt: &self.prompt,
            mensagem: descrever_pedido(&pedido, self.relogio.agora().date()),
        };
        self.gerador
            .executar(chamada, |texto, _origem| {
                Ok(EdicaoFase::da_ia(1, interpretar_fase(texto)?)?)
            })
            .await
    }
}

/// Tudo o que a pessoa escreveu vai como JSON na mensagem, nunca misturado às instruções (CA-RF04.7).
fn descrever_pedido(pedido: &PedidoFase<'_>, hoje: Date) -> String {
    let roadmap = pedido.roadmap;
    let mut fase_atual = Value::Null;
    let mut outras = Vec::new();
    for fase in &roadmap.fases {
        if fase.id == pedido.fase_id.para_uuid() {
            fase_atual = descrever_fase(fase);
        } else {
            outras.push(json!({
                "order": fase.ordem,
                "title": fase.titulo,
                "objective": fase.objetivo,
                "estimatedWeeks": fase.semanas_estimadas,
                "topics": fase.topicos,
            }));
        }
    }
    json!({
        "request": {
            "currentRole": roadmap.cargo_atual,
            "targetRole": roadmap.cargo_alvo,
            "experienceYears": roadmap.anos_experiencia,
            "currentStack": roadmap.stack,
            "weeklyHours": roadmap.horas_por_semana,
            "weeksUntilTarget": roadmap.prazo.and_then(|prazo| semanas_restantes(prazo, hoje)),
            "goals": roadmap.objetivos,
        },
        "currentPhase": fase_atual,
        "otherPhases": outras,
        "instruction": pedido.instrucao,
    })
    .to_string()
}

fn descrever_fase(fase: &DetalhesFase) -> Value {
    let mut tarefas = Vec::new();
    for tarefa in &fase.tarefas {
        tarefas.push(&tarefa.titulo);
    }
    let mut skills = Vec::new();
    for skill in &fase.skills {
        skills.push(&skill.nome);
    }
    json!({
        "order": fase.ordem,
        "title": fase.titulo,
        "objective": fase.objetivo,
        "estimatedWeeks": fase.semanas_estimadas,
        "topics": fase.topicos,
        "tasks": tarefas,
        "skills": skills,
    })
}

/// `None` depois do prazo: um número negativo não ajuda a dimensionar a fase.
fn semanas_restantes(prazo: Date, hoje: Date) -> Option<i64> {
    let semanas = (prazo - hoje).whole_weeks();
    (semanas > 0).then_some(semanas)
}
