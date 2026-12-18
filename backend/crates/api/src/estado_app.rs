use std::sync::Arc;

use application::autenticacao::casos_de_uso::{BuscarUsuarioDaSessao, Cadastrar, Entrar, Sair};
use application::saude::casos_de_uso::verificar_saude::VerificarSaude;

#[derive(Clone)]
pub struct EstadoApp {
    pub verificar_saude: Arc<VerificarSaude>,
    pub cadastrar: Arc<Cadastrar>,
    pub entrar: Arc<Entrar>,
    pub sair: Arc<Sair>,
    pub buscar_usuario_da_sessao: Arc<BuscarUsuarioDaSessao>,
}
