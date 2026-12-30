//! EVAL-01 (ADR-0007). Como rodar: evals/README.md.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod bloqueios;
mod caso;
mod execucao;
mod juiz;
mod relatorio;

use std::path::Path;
use std::sync::Arc;

use domain::ia::ProvedorLlm;
use infra::llm::{ModeloPadrao, prompt_fase, prompt_roadmap};
use serde_json::Map;
use time::OffsetDateTime;
use tokio::sync::Semaphore;

use caso::{Caso, ler_casos, pasta_evals};
use execucao::{Resultado, executar_caso};
use relatorio::{Cabecalho, montar_relatorio};

const CASOS_AO_MESMO_TEMPO: usize = 4;

fn variavel(nome: &str, padrao: String) -> String {
    match std::env::var(nome) {
        Ok(valor) if !valor.is_empty() => valor,
        _ => padrao,
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "chama a API do provedor e gera custo"]
async fn eval_01_roadmap() {
    executar("roadmap", prompt_roadmap().versao).await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "chama a API do provedor e gera custo"]
async fn eval_01_fase() {
    executar("fase", prompt_fase().versao).await;
}

async fn executar(conjunto: &'static str, versao_prompt: String) {
    let chave = std::env::var("EVAL_CHAVE").expect("defina EVAL_CHAVE");
    let provedor = ProvedorLlm::de_texto(&variavel("EVAL_PROVEDOR", "xai".to_string())).unwrap();
    let padrao = ModeloPadrao::do_provedor(provedor).unwrap();
    let modelo = variavel("EVAL_MODELO", padrao.modelo);
    let esforco = variavel("EVAL_ESFORCO", padrao.esforco.unwrap_or_default());

    let vagas = Arc::new(Semaphore::new(CASOS_AO_MESMO_TEMPO));
    let mut execucoes = Vec::new();
    for caso in ler_casos(conjunto) {
        let (vagas, chave) = (vagas.clone(), chave.clone());
        let (modelo, esforco) = (modelo.clone(), esforco.clone());
        execucoes.push(tokio::spawn(async move {
            let _vaga = vagas.acquire().await.unwrap();
            let padrao = ModeloPadrao::novo(&modelo, Some(&esforco));
            executar_caso(caso, &chave, provedor, padrao).await
        }));
    }
    let mut resultados: Vec<Resultado> = Vec::new();
    for execucao in execucoes {
        resultados.push(execucao.await.unwrap());
    }

    let cabecalho = Cabecalho {
        conjunto,
        data: OffsetDateTime::now_utc().date().to_string(),
        versao_prompt,
        provedor,
        modelo,
        esforco,
    };
    gravar(&cabecalho, &resultados);
}

fn gravar(cabecalho: &Cabecalho, resultados: &[Resultado]) {
    let mut planos = Map::new();
    for resultado in resultados {
        if let Ok(avaliado) = &resultado.geracao {
            planos.insert(resultado.caso.id.clone(), avaliado.plano.clone());
        }
    }
    if let (true, Some(primeiro)) = (planos.is_empty(), resultados.first()) {
        let erro = primeiro.geracao.as_ref().err();
        panic!("nada foi gerado, então não há relatório. Primeiro erro: {erro:?}");
    }

    let Cabecalho {
        conjunto,
        data,
        versao_prompt,
        modelo,
        esforco,
        ..
    } = cabecalho;
    let nome = format!("{data}-{conjunto}-{versao_prompt}-{modelo}-{esforco}");
    let relatorio = pasta_evals().join(format!("reports/{nome}.md"));
    let arquivo_dos_planos = pasta_evals().join(format!("planos/{nome}.json"));
    escrever(&relatorio, &montar_relatorio(cabecalho, resultados));
    escrever(
        &arquivo_dos_planos,
        &serde_json::to_string_pretty(&planos).unwrap(),
    );
}

fn escrever(arquivo: &Path, texto: &str) {
    std::fs::create_dir_all(arquivo.parent().unwrap()).unwrap();
    std::fs::write(arquivo, texto).unwrap();
    eprintln!("Gravado: {}", arquivo.display());
}

#[test]
fn golden_tem_quinze_casos_validos_e_distintos() {
    let casos: Vec<Caso> = ler_casos("roadmap");
    let hoje = OffsetDateTime::now_utc().date();
    let mut ids = std::collections::HashSet::new();
    let mut injecoes = 0;
    for caso in &casos {
        caso.pedido.validar(hoje).unwrap();
        assert!(ids.insert(&caso.id), "{} repetido", caso.id);
        injecoes += usize::from(caso.injecao);
    }
    assert!(casos.len() >= 15);
    assert!(injecoes >= 3);
}

#[test]
fn golden_de_fase_tem_cinco_casos_validos() {
    let casos = ler_casos("fase");
    let hoje = OffsetDateTime::now_utc().date();
    let mut injecoes = 0;
    for caso in &casos {
        caso.pedido.validar(hoje).unwrap();
        let fase = caso.fase.as_ref().unwrap();
        assert!((1..=fase.total_de_fases()).contains(&fase.posicao), "{}", caso.id);
        injecoes += usize::from(caso.injecao);
    }
    assert!(casos.len() >= 5);
    assert!(injecoes >= 2);
}
