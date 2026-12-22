#![allow(clippy::unwrap_used)]

use std::time::Duration;

use application::ia::ErroLlm;
use application::roadmaps::portas::{FalhaGeracao, GeradorLlm, PedidoGeracao, RespostaLlm};
use domain::ia::{ChaveApi, ProvedorLlm, UrlBaseLlm};
use infra::llm::{GeradorHttp, ModeloPadrao, UrlsProvedores};
use serde_json::{Value, json};
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const CHAVE: &str = "sk-FALSAabcdefghij7f3a";

async fn servidor(caminho: &str, esperado: Value, resposta: ResponseTemplate) -> MockServer {
    let servidor = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(caminho))
        .and(body_partial_json(esperado))
        .respond_with(resposta)
        .expect(1)
        .mount(&servidor)
        .await;
    servidor
}

async fn gerar(
    provedor: ProvedorLlm,
    servidor: &MockServer,
    url_base: Option<&UrlBaseLlm>,
) -> Result<RespostaLlm, FalhaGeracao> {
    let urls = UrlsProvedores {
        anthropic: servidor.uri(),
        openai: servidor.uri(),
        xai: servidor.uri(),
    };
    let chave = ChaveApi::new(CHAVE).unwrap();
    let pedido = PedidoGeracao {
        provedor,
        url_base,
        chave: &chave,
        modelo: "modelo",
        instrucoes: "instruções",
        mensagem: "pedido",
        schema: r#"{"type":"object"}"#,
        maximo_tokens: 100,
    };
    GeradorHttp::com_urls(urls, Duration::from_millis(500))
        .gerar_estruturado(pedido)
        .await
}

#[tokio::test]
async fn anthropic_usa_output_config_e_le_os_blocos_de_texto() {
    let esperado = json!({
        "model": "modelo", "max_tokens": 100, "system": "instruções",
        "output_config": { "format": { "type": "json_schema", "schema": { "type": "object" } } },
    });
    let resposta = ResponseTemplate::new(200).set_body_json(json!({
        "content": [{ "type": "thinking", "thinking": "" }, { "type": "text", "text": "{}" }],
        "usage": { "input_tokens": 7, "output_tokens": 9 },
    }));
    let servidor = servidor("/messages", esperado, resposta).await;

    let gerada = gerar(ProvedorLlm::Anthropic, &servidor, None).await.ok().unwrap();

    assert_eq!(gerada.texto, "{}");
    assert_eq!((gerada.tokens_entrada, gerada.tokens_saida), (Some(7), Some(9)));
}

#[tokio::test]
async fn openai_e_xai_usam_chat_completions_com_schema_estrito() {
    for provedor in [ProvedorLlm::Openai, ProvedorLlm::Xai] {
        let esperado = json!({
            "max_completion_tokens": 100,
            "response_format": { "type": "json_schema", "json_schema": { "strict": true } },
        });
        let resposta = ResponseTemplate::new(200).set_body_json(json!({
            "choices": [{ "message": { "content": "{}" } }],
            "usage": { "prompt_tokens": 7, "completion_tokens": 9 },
        }));
        let servidor = servidor("/chat/completions", esperado, resposta).await;

        let gerada = gerar(provedor, &servidor, None).await.ok().unwrap();

        assert_eq!(gerada.texto, "{}");
        assert_eq!(gerada.tokens_saida, Some(9));
    }
}

#[tokio::test]
async fn rnf_14_normaliza_o_erro_e_respeita_o_retry_after() {
    let resposta = ResponseTemplate::new(429).insert_header("retry-after", "3");
    let servidor = servidor("/chat/completions", json!({}), resposta).await;

    let falha = gerar(ProvedorLlm::Openai, &servidor, None).await.err().unwrap();

    assert_eq!(falha.erro, ErroLlm::LimiteRequisicoes);
    assert_eq!(falha.esperar, Some(Duration::from_secs(3)));
}

#[tokio::test]
async fn rnf_14_so_401_na_geracao_acusa_a_chave() {
    for (status, esperado) in [(401, ErroLlm::ChaveInvalida), (403, ErroLlm::PedidoRecusado)] {
        let resposta = ResponseTemplate::new(status);
        let servidor = servidor("/chat/completions", json!({}), resposta).await;

        let falha = gerar(ProvedorLlm::Xai, &servidor, None).await.err().unwrap();

        assert_eq!(falha.erro, esperado, "{status}");
    }
}

#[tokio::test]
async fn provedor_lento_vira_timeout() {
    let resposta = ResponseTemplate::new(200).set_delay(Duration::from_secs(2));
    let servidor = servidor("/messages", json!({}), resposta).await;

    let falha = gerar(ProvedorLlm::Anthropic, &servidor, None)
        .await
        .err()
        .unwrap();

    assert_eq!(falha.erro, ErroLlm::Timeout);
}

#[tokio::test]
async fn resposta_sem_texto_ou_grande_demais_nao_passa() {
    let recusa = ResponseTemplate::new(200).set_body_json(json!({ "choices": [] }));
    let enorme = ResponseTemplate::new(200).set_body_string("a".repeat(1_000_001));
    let com_recusa = servidor("/chat/completions", json!({}), recusa).await;
    let com_enorme = servidor("/chat/completions", json!({}), enorme).await;

    let vazia = gerar(ProvedorLlm::Openai, &com_recusa, None).await.ok().unwrap();
    let falha = gerar(ProvedorLlm::Openai, &com_enorme, None).await.err().unwrap();

    assert_eq!(vazia.texto, "");
    assert_eq!(falha.erro, ErroLlm::ProvedorIndisponivel);
}

#[tokio::test]
async fn ca_rf02_4_url_interna_nao_recebe_requisicao() {
    let servidor = MockServer::start().await;
    let interna = UrlBaseLlm::new("https://127.0.0.1/v1").unwrap();

    let falha = gerar(ProvedorLlm::OpenaiCompatible, &servidor, Some(&interna))
        .await
        .err()
        .unwrap();

    assert_eq!(falha.erro, ErroLlm::DestinoNaoPermitido);
    assert!(servidor.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn resposta_cortada_ou_recusada_vira_texto_vazio() {
    for motivo in ["max_tokens", "refusal", "schema_enforcement_failed"] {
        let resposta = ResponseTemplate::new(200).set_body_json(json!({
            "stop_reason": motivo, "content": [{ "type": "text", "text": "{}" }],
        }));
        let servidor = servidor("/messages", json!({}), resposta).await;

        let gerada = gerar(ProvedorLlm::Anthropic, &servidor, None).await.ok().unwrap();

        assert_eq!(gerada.texto, "", "{motivo}");
    }
    let cortada = ResponseTemplate::new(200).set_body_json(json!({
        "choices": [{ "finish_reason": "length", "message": { "content": "{}" } }],
    }));
    let servidor = servidor("/chat/completions", json!({}), cortada).await;

    let gerada = gerar(ProvedorLlm::Openai, &servidor, None).await.ok().unwrap();

    assert_eq!(gerada.texto, "");
}

async fn corpo_enviado(provedor: ProvedorLlm, caminho: &str, padrao: &str) -> Value {
    let servidor = servidor(
        caminho,
        json!({}),
        ResponseTemplate::new(200).set_body_json(json!({})),
    )
    .await;
    let urls = UrlsProvedores {
        anthropic: servidor.uri(),
        openai: servidor.uri(),
        xai: servidor.uri(),
    };
    let gerador = GeradorHttp::com_urls(urls, Duration::from_secs(5))
        .com_padrao(provedor, ModeloPadrao::novo(padrao, Some("low")));

    gerador
        .gerar_estruturado(pedido_simples(provedor))
        .await
        .ok()
        .unwrap();

    servidor.received_requests().await.unwrap()[0]
        .body_json()
        .unwrap()
}

#[tokio::test]
async fn esforco_acompanha_so_o_modelo_padrao() {
    for (padrao, esperado) in [("modelo", json!("low")), ("outro", Value::Null)] {
        let anthropic = corpo_enviado(ProvedorLlm::Anthropic, "/messages", padrao).await;
        let xai = corpo_enviado(ProvedorLlm::Xai, "/chat/completions", padrao).await;

        assert_eq!(anthropic["output_config"]["effort"], esperado);
        assert_eq!(xai["reasoning_effort"], esperado);
    }
}

#[tokio::test]
async fn tokens_de_raciocinio_da_xai_entram_na_saida() {
    let uso = json!({ "usage": {
        "completion_tokens": 9, "completion_tokens_details": { "reasoning_tokens": 94 },
    }});
    let resposta = ResponseTemplate::new(200).set_body_json(uso);
    let servidor = servidor("/chat/completions", json!({}), resposta).await;

    let gerada = gerar(ProvedorLlm::Xai, &servidor, None).await.ok().unwrap();

    assert_eq!(gerada.tokens_saida, Some(103));
}

fn pedido_simples(provedor: ProvedorLlm) -> PedidoGeracao<'static> {
    PedidoGeracao {
        provedor,
        url_base: None,
        chave: Box::leak(Box::new(ChaveApi::new(CHAVE).unwrap())),
        modelo: "modelo",
        instrucoes: "instruções",
        mensagem: "pedido",
        schema: "{}",
        maximo_tokens: 100,
    }
}
