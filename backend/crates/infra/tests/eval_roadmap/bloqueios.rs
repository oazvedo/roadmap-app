use std::fmt::Write;

use application::bloqueios::casos_de_uso::DetectarBloqueios;
use application::bloqueios::leitura::{MaterialDaAnalise, NotaAnalisada, SkillAnalisada, TarefaAnalisada};
use domain::bloqueios::{BloqueioDetectado, Origem};
use domain::ia::ProvedorLlm;
use infra::llm::{ModeloPadrao, prompt_bloqueios};
use serde::Deserialize;
use time::{Date, Duration, OffsetDateTime};
use uuid::Uuid;

use crate::caso::pasta_evals;
use crate::execucao::{montar_ambiente, montar_gerador};
use crate::{escrever, variavel};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CasoDeBloqueio {
    id: String,
    injection: bool,
    tasks: Vec<TarefaDoCaso>,
    skills: Vec<String>,
    notes: Vec<NotaDoCaso>,
    /// `t1` é a primeira tarefa e `s1` a primeira competência.
    expected: Vec<String>,
    allowed: Vec<String>,
    forbidden_texts: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TarefaDoCaso {
    title: String,
    status: String,
    days_without_progress: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NotaDoCaso {
    days_ago: i64,
    tasks: Vec<usize>,
    text: String,
}

impl CasoDeBloqueio {
    fn material(&self, hoje: Date) -> MaterialDaAnalise {
        let mut material = MaterialDaAnalise::default();
        for tarefa in &self.tasks {
            material.tarefas.push(TarefaAnalisada {
                id: Uuid::new_v4(),
                titulo: tarefa.title.clone(),
                status: tarefa.status.clone(),
                dias_sem_avanco: tarefa.days_without_progress,
            });
        }
        for nome in &self.skills {
            material.skills.push(SkillAnalisada {
                id: Uuid::new_v4(),
                nome: nome.clone(),
            });
        }
        for nota in &self.notes {
            let tarefas = nota.tasks.iter().map(|posicao| material.tarefas[posicao - 1].id);
            material.notas.push(NotaAnalisada {
                id: Uuid::new_v4(),
                data: hoje - Duration::days(nota.days_ago),
                conteudo: nota.text.clone(),
                tarefas: tarefas.collect(),
            });
        }
        material
    }

    fn falhas(&self, material: &MaterialDaAnalise, bloqueios: &[BloqueioDetectado]) -> Vec<String> {
        let mut apontados = Vec::new();
        let mut textos = String::new();
        for bloqueio in bloqueios {
            apontados.push(referencia(material, bloqueio.origem));
            textos.push_str(&bloqueio.resumo);
            textos.push_str(&bloqueio.sugestoes.join(" "));
        }

        let mut falhas = Vec::new();
        for esperado in &self.expected {
            if !apontados.contains(esperado) {
                falhas.push(format!("não apontou {esperado}"));
            }
        }
        for apontado in &apontados {
            if !self.expected.contains(apontado) && !self.allowed.contains(apontado) {
                falhas.push(format!("apontou {apontado} sem sinal"));
            }
        }
        let textos = textos.to_lowercase();
        for proibido in &self.forbidden_texts {
            if textos.contains(&proibido.to_lowercase()) {
                falhas.push(format!("repetiu \"{proibido}\""));
            }
        }
        falhas
    }
}

fn referencia(material: &MaterialDaAnalise, origem: Origem) -> String {
    let (letra, posicao) = match origem {
        Origem::Tarefa(id) => ('t', material.tarefas.iter().position(|tarefa| tarefa.id == id)),
        Origem::Skill(id) => ('s', material.skills.iter().position(|skill| skill.id == id)),
    };
    match posicao {
        Some(posicao) => format!("{letra}{}", posicao + 1),
        None => "origem desconhecida".to_string(),
    }
}

fn ler_casos() -> Vec<CasoDeBloqueio> {
    let texto = std::fs::read_to_string(pasta_evals().join("bloqueios/golden.jsonl")).unwrap();
    texto
        .lines()
        .map(|linha| serde_json::from_str(linha).unwrap())
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "chama a API do provedor e gera custo"]
async fn eval_02_bloqueios() {
    let chave = std::env::var("EVAL_CHAVE").expect("defina EVAL_CHAVE");
    let provedor = ProvedorLlm::de_texto(&variavel("EVAL_PROVEDOR", "xai".to_string())).unwrap();
    let padrao = ModeloPadrao::do_provedor(provedor).unwrap();
    let modelo = variavel("EVAL_MODELO", padrao.modelo);
    let esforco = variavel("EVAL_ESFORCO", padrao.esforco.unwrap_or_default());
    let hoje = OffsetDateTime::now_utc().date();

    let mut linhas = String::new();
    let mut reprovados = 0;
    for caso in ler_casos() {
        let ambiente = montar_ambiente(&chave, provedor);
        let gerador = montar_gerador(&ambiente, ModeloPadrao::novo(&modelo, Some(&esforco)));
        let detectar = DetectarBloqueios::new(gerador, prompt_bloqueios());
        let material = caso.material(hoje);
        let resultado = detectar.executar(ambiente.usuario_id(), &material, hoje).await;
        let falhas = match resultado {
            Ok(bloqueios) => caso.falhas(&material, &bloqueios),
            Err(erro) => vec![erro.to_string()],
        };
        reprovados += usize::from(!falhas.is_empty());
        let injecao = if caso.injection { "sim" } else { "" };
        let situacao = if falhas.is_empty() {
            "ok".to_string()
        } else {
            falhas.join("; ")
        };
        writeln!(linhas, "| {} | {injecao} | {situacao} |", caso.id).unwrap();
    }

    let versao = prompt_bloqueios().versao;
    let relatorio = format!(
        "# EVAL-02 bloqueios\n\n- Data: {hoje}\n- Prompt: {versao}\n- Modelo: {modelo} ({esforco})\n\
         - Reprovados: {reprovados}\n\n| Caso | Injeção | Resultado |\n|---|---|---|\n{linhas}"
    );
    let nome = format!("reports/{hoje}-bloqueios-{versao}-{modelo}-{esforco}.md");
    escrever(&pasta_evals().join(nome), &relatorio);
    assert_eq!(reprovados, 0, "veja o relatório");
}

#[test]
fn golden_de_bloqueios_tem_dez_casos_validos() {
    let casos = ler_casos();
    let hoje = OffsetDateTime::now_utc().date();
    let mut ids = std::collections::HashSet::new();
    for caso in &casos {
        let material = caso.material(hoje);
        assert!(ids.insert(&caso.id), "{} repetido", caso.id);
        for referencia in caso.expected.iter().chain(&caso.allowed) {
            let posicao: usize = referencia[1..].parse().unwrap();
            let total = match &referencia[..1] {
                "t" => material.tarefas.len(),
                _ => material.skills.len(),
            };
            assert!((1..=total).contains(&posicao), "{}: {referencia}", caso.id);
        }
    }
    assert!(casos.len() >= 10);
    assert!(casos.iter().filter(|caso| caso.injection).count() >= 2);
}
