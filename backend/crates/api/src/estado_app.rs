use std::sync::Arc;

use application::autenticacao::casos_de_uso::{BuscarUsuarioDaSessao, Cadastrar, Entrar, Sair};
use application::bloqueios::casos_de_uso::{
    AdicionarSugestao, AnalisarProgresso, DesfazerSugestao, ListarBloqueios, ResolverBloqueio,
    ResumirBloqueios,
};
use application::ia::casos_de_uso::{ObterConfigLlm, RemoverConfigLlm, SalvarConfigLlm};
use application::notas::casos_de_uso::{CriarNota, EditarNota, ExcluirNota, ListarNotas};
use application::roadmaps::casos_de_uso::{
    AceitarFase, ConcluirFase, EditarFase, EscreverFase, ListarRoadmaps, MudarStatusTarefa, ObterRoadmap,
    RegenerarFase, RejeitarFase, ReordenarFases, SolicitarRoadmap,
};
use application::saude::casos_de_uso::verificar_saude::VerificarSaude;
use application::skills::casos_de_uso::{DesfazerStatusSkill, ListarSkills, MudarStatusSkill, ResumirSkills};

#[derive(Clone)]
pub struct EstadoApp {
    pub verificar_saude: Arc<VerificarSaude>,
    pub cadastrar: Arc<Cadastrar>,
    pub entrar: Arc<Entrar>,
    pub sair: Arc<Sair>,
    pub buscar_usuario_da_sessao: Arc<BuscarUsuarioDaSessao>,
    pub ia: EstadoIa,
    pub roadmaps: EstadoRoadmaps,
    pub notas: EstadoNotas,
    pub bloqueios: EstadoBloqueios,
    pub skills: EstadoSkills,
}

#[derive(Clone)]
pub struct EstadoSkills {
    pub listar: Arc<ListarSkills>,
    pub resumir: Arc<ResumirSkills>,
    pub mudar_status: Arc<MudarStatusSkill>,
    pub desfazer_status: Arc<DesfazerStatusSkill>,
}

#[derive(Clone)]
pub struct EstadoBloqueios {
    pub listar: Arc<ListarBloqueios>,
    pub resolver: Arc<ResolverBloqueio>,
    pub resumir: Arc<ResumirBloqueios>,
    pub adicionar_sugestao: Arc<AdicionarSugestao>,
    pub desfazer_sugestao: Arc<DesfazerSugestao>,
    pub analisar: Arc<AnalisarProgresso>,
}

#[derive(Clone)]
pub struct EstadoNotas {
    pub criar: Arc<CriarNota>,
    pub listar: Arc<ListarNotas>,
    pub editar: Arc<EditarNota>,
    pub excluir: Arc<ExcluirNota>,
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
    pub regenerar: Arc<RegenerarFase>,
    pub trilha: EstadoTrilha,
}

#[derive(Clone)]
pub struct EstadoTrilha {
    pub aceitar: Arc<AceitarFase>,
    pub rejeitar: Arc<RejeitarFase>,
    pub concluir: Arc<ConcluirFase>,
    pub mudar_tarefa: Arc<MudarStatusTarefa>,
    pub editar: Arc<EditarFase>,
    pub escrever: Arc<EscreverFase>,
    pub reordenar: Arc<ReordenarFases>,
}
