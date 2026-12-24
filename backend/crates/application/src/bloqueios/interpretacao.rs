use domain::bloqueios::{
    BloqueioDetectado, DadosBloqueio, ErroDeteccao, Origem, Severidade, conferir_deteccao, tarefa_parada,
};
use serde::Deserialize;

use crate::bloqueios::leitura::MaterialDaAnalise;
use crate::roadmaps::ErroSaida;
use crate::roadmaps::ler_objeto;

/// O formato que o schema do prompt pede à IA (contrato externo, em inglês).
#[derive(Deserialize)]
struct Resposta {
    blockers: Vec<BloqueioDaResposta>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BloqueioDaResposta {
    origin_ref: String,
    severity: SeveridadeDaResposta,
    summary: String,
    note_refs: Vec<String>,
    suggestions: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum SeveridadeDaResposta {
    Low,
    Medium,
    High,
}

pub fn interpretar_bloqueios(
    texto: &str,
    material: &MaterialDaAnalise,
) -> Result<Vec<BloqueioDetectado>, ErroSaida> {
    let resposta: Resposta = ler_objeto(texto)?;
    let mut dados = Vec::new();
    for bloqueio in resposta.blockers {
        dados.push(converter(bloqueio, material)?);
    }
    Ok(conferir_deteccao(dados)?)
}

fn converter(
    bloqueio: BloqueioDaResposta,
    material: &MaterialDaAnalise,
) -> Result<DadosBloqueio, ErroDeteccao> {
    let (origem, origem_parada) = achar_origem(&bloqueio.origin_ref, material)?;
    let mut notas = Vec::new();
    for referencia in &bloqueio.note_refs {
        notas.push(achar(&material.notas, 'n', referencia)?.id);
    }
    Ok(DadosBloqueio {
        origem,
        origem_parada,
        severidade: match bloqueio.severity {
            SeveridadeDaResposta::Low => Severidade::Low,
            SeveridadeDaResposta::Medium => Severidade::Medium,
            SeveridadeDaResposta::High => Severidade::High,
        },
        resumo: bloqueio.summary,
        notas,
        sugestoes: bloqueio.suggestions,
    })
}

fn achar_origem(referencia: &str, material: &MaterialDaAnalise) -> Result<(Origem, bool), ErroDeteccao> {
    if referencia.starts_with('t') {
        let tarefa = achar(&material.tarefas, 't', referencia)?;
        return Ok((Origem::Tarefa(tarefa.id), tarefa_parada(tarefa.dias_sem_avanco)));
    }
    let skill = achar(&material.skills, 's', referencia)?;
    Ok((Origem::Skill(skill.id), false))
}

fn achar<'a, T>(itens: &'a [T], prefixo: char, referencia: &str) -> Result<&'a T, ErroDeteccao> {
    let posicao: Option<usize> = referencia
        .strip_prefix(prefixo)
        .and_then(|numero| numero.parse().ok());
    posicao
        .and_then(|posicao| posicao.checked_sub(1))
        .and_then(|indice| itens.get(indice))
        .ok_or(ErroDeteccao::ReferenciaDesconhecida)
}

#[cfg(test)]
mod testes {
    use serde_json::{Value, json};
    use time::macros::date;
    use uuid::Uuid;

    use super::*;
    use crate::bloqueios::descrever_material;
    use crate::bloqueios::leitura::{NotaAnalisada, SkillAnalisada, TarefaAnalisada};

    fn material() -> MaterialDaAnalise {
        let tarefa = TarefaAnalisada {
            id: Uuid::new_v4(),
            titulo: "Dar feedback difícil".to_string(),
            status: "in_progress".to_string(),
            dias_sem_avanco: Some(10),
        };
        let nota = NotaAnalisada {
            id: Uuid::new_v4(),
            data: date!(2026 - 12 - 20),
            conteudo: "Travei \"de novo\"".to_string(),
            tarefas: vec![tarefa.id, Uuid::new_v4()],
        };
        MaterialDaAnalise {
            tarefas: vec![tarefa],
            skills: vec![SkillAnalisada {
                id: Uuid::new_v4(),
                nome: "Feedback".to_string(),
            }],
            notas: vec![nota],
        }
    }

    fn resposta(origem: &str, notas: Value) -> String {
        json!({ "blockers": [{
            "originRef": origem, "severity": "medium", "summary": "Travou",
            "noteRefs": notas, "suggestions": ["Pedir ajuda"],
        }] })
        .to_string()
    }

    #[test]
    fn ca_06_2_troca_as_referencias_pelos_ids_enviados() {
        let material = material();

        let na_skill = interpretar_bloqueios(&resposta("s1", json!(["n1"])), &material).unwrap();
        let na_tarefa = interpretar_bloqueios(&resposta("t1", json!([])), &material).unwrap();

        assert_eq!(na_skill[0].origem, Origem::Skill(material.skills[0].id));
        assert_eq!(na_skill[0].notas, [material.notas[0].id]);
        assert_eq!(na_skill[0].severidade, Severidade::Medium);
        assert_eq!(na_tarefa[0].origem, Origem::Tarefa(material.tarefas[0].id));
    }

    #[test]
    fn ca_06_1_recusa_referencia_que_nao_foi_enviada() {
        let id_solto = Uuid::new_v4().to_string();
        for (origem, notas) in [
            ("t2", json!(["n1"])),
            ("s0", json!(["n1"])),
            ("n1", json!(["n1"])),
            (id_solto.as_str(), json!(["n1"])),
            ("s1", json!(["n2"])),
            ("s1", json!(["t1"])),
        ] {
            let erro = interpretar_bloqueios(&resposta(origem, notas), &material()).err();

            let esperado = ErroSaida::BloqueiosForaDasRegras(ErroDeteccao::ReferenciaDesconhecida);
            assert_eq!(erro, Some(esperado), "{origem}");
        }
    }

    #[test]
    fn ca_06_4_separa_json_quebrado_de_formato_errado() {
        let material = material();
        let quebrado = interpretar_bloqueios("sem json", &material).err();
        let errado = resposta("s1", json!(["n1"])).replace("medium", "urgent");

        assert_eq!(quebrado, Some(ErroSaida::JsonInvalido));
        let erro = interpretar_bloqueios(&errado, &material).err();
        assert!(matches!(erro, Some(ErroSaida::ForaDoFormato(_))), "{erro:?}");
    }

    #[test]
    fn a_mensagem_liga_a_nota_so_as_tarefas_enviadas() {
        let mensagem: Value =
            serde_json::from_str(&descrever_material(&material(), date!(2026 - 12 - 24))).unwrap();

        assert_eq!(mensagem["today"], "2026-12-24");
        assert_eq!(mensagem["tasks"][0]["ref"], "t1");
        assert_eq!(mensagem["tasks"][0]["daysWithoutProgress"], 10);
        assert_eq!(mensagem["skills"][0]["ref"], "s1");
        assert_eq!(mensagem["notes"][0]["tasks"], json!(["t1"]));
        assert_eq!(mensagem["notes"][0]["text"], "Travei \"de novo\"");
    }
}
