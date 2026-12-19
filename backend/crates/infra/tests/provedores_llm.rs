#![allow(clippy::unwrap_used)]

use std::time::Duration;

use application::ia::ErroLlm;
use application::ia::portas::TestadorChaveLlm;
use domain::ia::{ChaveApi, ProvedorLlm, UrlBaseLlm};
use infra::llm::{TestadorChaveHttp, UrlsProvedores};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const CHAVE: &str = "sk-ant-api03-FALSAabcdefghij7f3a";

fn chave() -> ChaveApi {
    ChaveApi::new(CHAVE).unwrap()
}

fn testador_para(servidor: &MockServer, prazo: Duration) -> TestadorChaveHttp {
    let base = format!("{}/v1", servidor.uri());
    let urls = UrlsProvedores {
        anthropic: base.clone(),
        openai: base.clone(),
        xai: base,
    };
    TestadorChaveHttp::com_urls(urls, prazo)
}

async fn servidor_respondendo(resposta: ResponseTemplate) -> MockServer {
    let servidor = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(resposta)
        .mount(&servidor)
        .await;
    servidor
}

async fn testar(servidor: &MockServer, provedor: ProvedorLlm) -> Result<(), ErroLlm> {
    testador_para(servidor, Duration::from_secs(5))
        .testar(provedor, None, &chave())
        .await
}

#[tokio::test]
async fn anthropic_manda_a_chave_em_x_api_key_com_a_versao() {
    let servidor = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .and(header("x-api-key", CHAVE))
        .and(header("anthropic-version", "2023-06-01"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&servidor)
        .await;

    assert_eq!(testar(&servidor, ProvedorLlm::Anthropic).await, Ok(()));
}

#[tokio::test]
async fn openai_e_xai_mandam_a_chave_como_bearer() {
    for provedor in [ProvedorLlm::Openai, ProvedorLlm::Xai] {
        let servidor = MockServer::start().await;
        let autorizacao = format!("Bearer {CHAVE}");
        Mock::given(method("GET"))
            .and(path("/v1/models"))
            .and(header("authorization", autorizacao.as_str()))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&servidor)
            .await;

        assert_eq!(testar(&servidor, provedor).await, Ok(()), "{provedor:?}");
    }
}

#[tokio::test]
async fn ca_02_2_chave_recusada_em_todos_os_provedores() {
    for provedor in [ProvedorLlm::Anthropic, ProvedorLlm::Openai, ProvedorLlm::Xai] {
        for status in [401, 403] {
            let servidor = servidor_respondendo(ResponseTemplate::new(status)).await;

            assert_eq!(
                testar(&servidor, provedor).await,
                Err(ErroLlm::ChaveInvalida),
                "{provedor:?} {status}"
            );
        }
    }
}

#[tokio::test]
async fn ca_02_3_limite_e_cota_sao_mensagens_diferentes() {
    let limite =
        servidor_respondendo(ResponseTemplate::new(429).set_body_string("rate limit exceeded")).await;
    let cota =
        servidor_respondendo(ResponseTemplate::new(429).set_body_string("You exceeded your current quota"))
            .await;
    let sem_credito = servidor_respondendo(ResponseTemplate::new(402)).await;

    assert_eq!(
        testar(&limite, ProvedorLlm::Openai).await,
        Err(ErroLlm::LimiteRequisicoes)
    );
    assert_eq!(
        testar(&cota, ProvedorLlm::Openai).await,
        Err(ErroLlm::CotaEsgotada)
    );
    assert_eq!(
        testar(&sem_credito, ProvedorLlm::Anthropic).await,
        Err(ErroLlm::CotaEsgotada)
    );
}

#[tokio::test]
async fn erro_do_provedor_vira_indisponivel() {
    let servidor = servidor_respondendo(ResponseTemplate::new(503)).await;

    assert_eq!(
        testar(&servidor, ProvedorLlm::Xai).await,
        Err(ErroLlm::ProvedorIndisponivel)
    );
}

#[tokio::test]
async fn provedor_que_demora_vira_timeout() {
    let servidor =
        servidor_respondendo(ResponseTemplate::new(200).set_delay(Duration::from_millis(500))).await;
    let testador = testador_para(&servidor, Duration::from_millis(100));

    let resultado = testador.testar(ProvedorLlm::Openai, None, &chave()).await;

    assert_eq!(resultado, Err(ErroLlm::Timeout));
}

#[tokio::test]
async fn sem_conexao_vira_indisponivel() {
    // A porta 1 não tem serviço: a conexão é recusada. Uma porta de mock já fechada poderia ser reaproveitada por outro teste.
    let base = "http://127.0.0.1:1/v1".to_string();
    let urls = UrlsProvedores {
        anthropic: base.clone(),
        openai: base.clone(),
        xai: base,
    };
    let testador = TestadorChaveHttp::com_urls(urls, Duration::from_secs(2));

    let resultado = testador.testar(ProvedorLlm::Openai, None, &chave()).await;

    assert_eq!(resultado, Err(ErroLlm::ProvedorIndisponivel));
}

#[tokio::test]
async fn nao_segue_redirecionamentos() {
    let servidor = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ResponseTemplate::new(302).insert_header("location", "/outro"))
        .mount(&servidor)
        .await;
    Mock::given(path("/outro"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&servidor)
        .await;

    let resultado = testar(&servidor, ProvedorLlm::Openai).await;

    assert_eq!(resultado, Err(ErroLlm::ProvedorIndisponivel));
}

#[tokio::test]
async fn ca_rf02_4_openai_compativel_recusa_destino_interno_sem_fazer_requisicao() {
    let servidor = MockServer::start().await;
    let porta = servidor.address().port();
    let testador = testador_para(&servidor, Duration::from_secs(2));

    for url in [
        format!("http://127.0.0.1:{porta}/v1"),
        format!("https://127.0.0.1:{porta}/v1"),
        "https://localhost/v1".to_string(),
        "https://10.0.0.5/v1".to_string(),
        "https://169.254.169.254/latest".to_string(),
    ] {
        let url_base = UrlBaseLlm::restaurar(url.clone());

        let resultado = testador
            .testar(ProvedorLlm::OpenaiCompatible, Some(&url_base), &chave())
            .await;

        assert_eq!(resultado, Err(ErroLlm::DestinoNaoPermitido), "{url}");
    }
    assert!(servidor.received_requests().await.unwrap().is_empty());
}
