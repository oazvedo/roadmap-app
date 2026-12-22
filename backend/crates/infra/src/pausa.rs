use std::time::Duration;

use application::roadmaps::portas::Pausa;
use async_trait::async_trait;

pub struct PausaTokio;

#[async_trait]
impl Pausa for PausaTokio {
    async fn esperar(&self, duracao: Duration) {
        tokio::time::sleep(duracao).await;
    }
}
