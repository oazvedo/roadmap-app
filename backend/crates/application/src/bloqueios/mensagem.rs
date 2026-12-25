use serde_json::{Value, json};
use time::Date;

use crate::bloqueios::leitura::MaterialDaAnalise;

/// A IA só vê referências curtas (`t1`, `s1`, `n1`), pela posição no material.
/// Tudo o que a pessoa escreveu vai como JSON na mensagem, nunca misturado às instruções.
pub fn descrever_material(material: &MaterialDaAnalise, hoje: Date) -> String {
    let mut tarefas = Vec::new();
    for (posicao, tarefa) in material.tarefas.iter().enumerate() {
        tarefas.push(json!({
            "ref": format!("t{}", posicao + 1),
            "title": tarefa.titulo,
            "status": tarefa.status,
            "daysWithoutProgress": tarefa.dias_sem_avanco,
        }));
    }
    let mut skills = Vec::new();
    for (posicao, skill) in material.skills.iter().enumerate() {
        skills.push(json!({ "ref": format!("s{}", posicao + 1), "name": skill.nome }));
    }
    let mut notas = Vec::new();
    for (posicao, nota) in material.notas.iter().enumerate() {
        notas.push(json!({
            "ref": format!("n{}", posicao + 1),
            "date": nota.data.to_string(),
            "tasks": referencias_das_tarefas(material, &nota.tarefas),
            "text": nota.conteudo,
        }));
    }
    json!({
        "today": hoje.to_string(),
        "tasks": tarefas,
        "skills": skills,
        "notes": notas,
    })
    .to_string()
}

/// Tarefa de fora da fase atual não tem referência e fica de fora.
fn referencias_das_tarefas(material: &MaterialDaAnalise, ids: &[uuid::Uuid]) -> Vec<Value> {
    let mut referencias = Vec::new();
    for (posicao, tarefa) in material.tarefas.iter().enumerate() {
        if ids.contains(&tarefa.id) {
            referencias.push(json!(format!("t{}", posicao + 1)));
        }
    }
    referencias
}
