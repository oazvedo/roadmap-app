use std::sync::Arc;

use application::autenticacao::casos_de_uso::{BuscarUsuarioDaSessao, Cadastrar, Entrar, Sair};
use application::ia::casos_de_uso::{ObterConfigLlm, RemoverConfigLlm, SalvarConfigLlm};
use application::roadmaps::casos_de_uso::{ListarRoadmaps, ObterRoadmap, SolicitarRoadmap};
use application::saude::casos_de_uso::verificar_saude::VerificarSaude;

#[derive(Clone)]
pub struct EstadoApp {
    pub verificar_saude: Arc<VerificarSaude>,
    pub cadastrar: Arc<Cadastrar>,
    pub entrar: Arc<Entrar>,
    pub sair: Arc<Sair>,
    pub buscar_usuario_da_sessao: Arc<BuscarUsuarioDaSessao>,
    pub ia: EstadoIa,
    pub roadmaps: EstadoRoadmaps,
}

#[derive(Clone)]
pub struct EstadoIa {
    pub salvar: Arc<SalvarConfigLlm>,
    pub obter: Arc<ObterConfigLlm>,
    pub remover: Arc<RemoverConfigLlm>,
}

#[derive(Clone)]
pub struct EstadoRoadmaps {
    pub solicitar: Arc<SolicitarRoadmap>,
    pub listar: Arc<ListarRoadmaps>,
    pub obter: Arc<ObterRoadmap>,
}
