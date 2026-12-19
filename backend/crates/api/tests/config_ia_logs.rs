// Arquivo com um teste só: outro teste em paralelo, sem captura, deixaria os logs vazios.
#![allow(clippy::unwrap_used)]

#[path = "comum/cenario_ia.rs"]
mod cenario_ia;
mod comum;

use std::io::Write;
use std::sync::{Arc, Mutex};

use sqlx::PgPool;
use tracing_subscriber::util::SubscriberInitExt;
use wiremock::ResponseTemplate;

use cenario_ia::{CHAVE, CHAVE_NOVA, Cenario, anthropic};

#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<u8>>>);

impl Write for Logs {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf02_3_nenhum_log_do_ciclo_contem_a_chave(pool: PgPool) {
    let logs = Logs::default();
    let destino = logs.clone();
    let _captura = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || destino.clone())
        .finish()
        .set_default();
    let cenario = Cenario::new(&pool).await;
    let ana = cenario.pessoa("ana@example.com").await;
    let eco = ResponseTemplate::new(401).set_body_string(format!("chave recusada: {CHAVE}"));

    cenario.provedor_responde(eco).await;
    let (_, recusa) = cenario.salvar(&ana, anthropic(CHAVE)).await;
    cenario.provedor_responde(ResponseTemplate::new(200)).await;
    cenario.salvar(&ana, anthropic(CHAVE)).await;
    cenario.consultar(&ana).await;
    cenario.salvar(&ana, anthropic(CHAVE_NOVA)).await;
    cenario.remover(&ana).await;

    let texto = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(texto.contains("/ai-config"));
    assert!(!texto.contains("FALSA"));
    assert!(!recusa.to_string().contains("FALSA"));
}
