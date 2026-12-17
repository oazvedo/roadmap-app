use std::sync::Arc;

use application::saude::casos_de_uso::verificar_saude::VerificarSaude;

/// Casos de uso disponíveis para os handlers. Montado uma vez em `inicializacao.rs`.
#[derive(Clone)]
pub struct EstadoApp {
    pub verificar_saude: Arc<VerificarSaude>,
}
