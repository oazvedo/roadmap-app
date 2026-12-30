use std::net::SocketAddr;
use std::sync::Arc;

use application::autenticacao::casos_de_uso::{AbrirSessao, BuscarUsuarioDaSessao, Cadastrar, Entrar, Sair};
use application::autenticacao::portas::{
    GeradorTokenSessao, HasherSenha, RepositorioBloqueiosLogin, RepositorioSessoes, RepositorioUsuarios,
};
use application::bloqueios::casos_de_uso::{
    AdicionarSugestao, AnalisarProgresso, DependenciasDaAnalise, DesfazerSugestao, DetectarBloqueios,
    ListarBloqueios, ResolverBloqueio, ResumirBloqueios,
};
use application::bloqueios::portas::{RepositorioBloqueios, RepositorioTarefasDeConselho};
use application::compartilhado::{ErroAplicacao, OperacaoUnica, Relogio};
use application::ia::casos_de_uso::{ObterChaveParaUso, ObterConfigLlm, RemoverConfigLlm, SalvarConfigLlm};
use application::ia::portas::{CifradorChave, RepositorioConfigsLlm, TestadorChaveLlm};
use application::notas::casos_de_uso::{CriarNota, EditarNota, ExcluirNota, ListarNotas};
use application::notas::portas::RepositorioNotas;
use application::roadmaps::casos_de_uso::{
    AceitarFase, ConcluirFase, EditarFase, EscreverFase, GerarFase, GerarRoadmap, ListarRoadmaps,
    MudarStatusTarefa, ObterRoadmap, RegenerarFase, RejeitarFase, ReordenarFases, SolicitarRoadmap,
};
use application::roadmaps::portas::{ConsultaRoadmaps, RepositorioTrilha};
use application::roadmaps::{DependenciasGerador, GeracaoUnica, GeradorComTentativas};
use application::saude::casos_de_uso::verificar_saude::VerificarSaude;
use application::saude::portas::VerificadorBanco;
use application::skills::casos_de_uso::{DesfazerStatusSkill, ListarSkills, MudarStatusSkill, ResumirSkills};
use application::skills::portas::RepositorioSkills;
use axum::http::HeaderValue;
use domain::sessoes::PoliticaSessao;
use infra::banco;
use infra::configuracao::{ChaveMestra, Configuracao, ErroConfiguracao};
use infra::llm::{GeradorHttp, TestadorChaveHttp, prompt_bloqueios, prompt_fase, prompt_roadmap};
use infra::pausa::PausaTokio;
use infra::relogio::RelogioSistema;
use infra::repositorios::{
    ConsultaRoadmapsPostgres, RegistroUsoLlmPostgres, RepositorioAnalisesPostgres,
    RepositorioBloqueiosLoginPostgres, RepositorioBloqueiosPostgres, RepositorioConfigsLlmPostgres,
    RepositorioIdempotenciaPostgres, RepositorioNotasPostgres, RepositorioRoadmapsPostgres,
    RepositorioSessoesPostgres, RepositorioSkillsPostgres, RepositorioTarefasDeConselhoPostgres,
    RepositorioTrilhaPostgres, RepositorioUsuariosPostgres,
};
use infra::saude::VerificadorBancoPostgres;
use infra::seguranca::{CifradorChaveAesGcm, GeradorTokenSessaoSistema, HasherSenhaArgon2};
use sqlx::PgPool;
use sqlx::migrate::MigrateError;
use time::Duration;
use tokio::net::TcpListener;

use crate::estado_app::{
    EstadoApp, EstadoBloqueios, EstadoIa, EstadoNotas, EstadoRoadmaps, EstadoSkills, EstadoTrilha,
};
use crate::rotas;

#[derive(Debug, thiserror::Error)]
pub enum ErroInicializacao {
    #[error(transparent)]
    Configuracao(#[from] ErroConfiguracao),
    #[error("DATABASE_URL inválida: {0}")]
    UrlBancoInvalida(#[from] sqlx::Error),
    #[error("falha ao aplicar as migrations: {0}")]
    Migrations(#[from] MigrateError),
    #[error("falha ao preparar a autenticação: {0}")]
    Autenticacao(#[from] ErroAplicacao),
    #[error("CORS_ALLOWED_ORIGIN inválida")]
    OrigemCorsInvalida,
    #[error("falha no servidor HTTP: {0}")]
    Servidor(#[from] std::io::Error),
}

/// Quem fala com os provedores de IA; os testes apontam para um provedor falso.
pub struct ClientesLlm {
    pub testador: TestadorChaveHttp,
    pub gerador: GeradorHttp,
}

struct PortasIa {
    configs: Arc<dyn RepositorioConfigsLlm>,
    cifrador: Arc<dyn CifradorChave>,
}

pub async fn iniciar_servidor() -> Result<(), ErroInicializacao> {
    let configuracao = Configuracao::carregar()?;
    let pool = banco::criar_pool(&configuracao.url_banco)?;
    let origem_cors = converter_origem_cors(&configuracao.origem_cors_permitida)?;
    banco::aplicar_migrations(&pool).await?;

    let politica = PoliticaSessao::new(
        Duration::hours(configuracao.horas_validade_sessao.into()),
        Duration::days(configuracao.dias_limite_sessao.into()),
    );
    let clientes = ClientesLlm {
        testador: TestadorChaveHttp::new(),
        gerador: GeradorHttp::new(),
    };
    let estado = montar_estado_app(pool, politica, configuracao.chave_mestra, clientes)?;
    let app = if configuracao.documentacao_habilitada {
        rotas::montar_rotas_com_documentacao(estado, origem_cors, configuracao.porta_api)
    } else {
        rotas::montar_rotas(estado, origem_cors)
    };

    let endereco = SocketAddr::from(([0, 0, 0, 0], configuracao.porta_api));
    let listener = TcpListener::bind(endereco).await?;
    tracing::info!(endereco = %endereco, "API iniciada");

    axum::serve(listener, app).await?;
    Ok(())
}

/// Único lugar que cria objetos concretos e liga as portas às implementações (docs/07 §4.5).
pub fn montar_estado_app(
    pool: PgPool,
    politica: PoliticaSessao,
    chave_mestra: ChaveMestra,
    clientes: ClientesLlm,
) -> Result<EstadoApp, ErroInicializacao> {
    let portas_ia = PortasIa {
        configs: Arc::new(RepositorioConfigsLlmPostgres::new(pool.clone())),
        cifrador: Arc::new(CifradorChaveAesGcm::new(chave_mestra)),
    };
    let ia = montar_estado_ia(&portas_ia, clientes.testador);
    let gerador_llm = montar_gerador(pool.clone(), &portas_ia, clientes.gerador);
    let bloqueios_de_progresso =
        montar_estado_bloqueios(pool.clone(), portas_ia.configs.clone(), gerador_llm.clone());
    let roadmaps = montar_estado_roadmaps(pool.clone(), gerador_llm);
    let relogio: Arc<dyn Relogio> = Arc::new(RelogioSistema);
    let hasher: Arc<dyn HasherSenha> = Arc::new(HasherSenhaArgon2::new()?);
    let gerador: Arc<dyn GeradorTokenSessao> = Arc::new(GeradorTokenSessaoSistema);
    let usuarios: Arc<dyn RepositorioUsuarios> = Arc::new(RepositorioUsuariosPostgres::new(pool.clone()));
    let sessoes: Arc<dyn RepositorioSessoes> = Arc::new(RepositorioSessoesPostgres::new(pool.clone()));
    let bloqueios: Arc<dyn RepositorioBloqueiosLogin> =
        Arc::new(RepositorioBloqueiosLoginPostgres::new(pool.clone()));
    let verificador_banco: Arc<dyn VerificadorBanco> = Arc::new(VerificadorBancoPostgres::new(pool.clone()));
    let abrir_sessao = || AbrirSessao::new(sessoes.clone(), gerador.clone(), politica, relogio.clone());

    let cadastrar = Cadastrar::new(usuarios.clone(), hasher.clone(), abrir_sessao(), relogio.clone());
    let entrar = Entrar::new(
        usuarios.clone(),
        bloqueios,
        hasher,
        abrir_sessao(),
        relogio.clone(),
    );
    let sair = Sair::new(sessoes.clone(), gerador.clone(), relogio.clone());
    let buscar_usuario_da_sessao = BuscarUsuarioDaSessao::new(sessoes, usuarios, gerador, politica, relogio);

    Ok(EstadoApp {
        verificar_saude: Arc::new(VerificarSaude::new(verificador_banco)),
        cadastrar: Arc::new(cadastrar),
        entrar: Arc::new(entrar),
        sair: Arc::new(sair),
        buscar_usuario_da_sessao: Arc::new(buscar_usuario_da_sessao),
        ia,
        roadmaps,
        notas: montar_estado_notas(pool.clone()),
        bloqueios: bloqueios_de_progresso,
        skills: montar_estado_skills(pool),
    })
}

fn montar_estado_ia(portas: &PortasIa, testador: TestadorChaveHttp) -> EstadoIa {
    let testador: Arc<dyn TestadorChaveLlm> = Arc::new(testador);
    let relogio: Arc<dyn Relogio> = Arc::new(RelogioSistema);
    let salvar = SalvarConfigLlm::new(portas.configs.clone(), portas.cifrador.clone(), testador, relogio);

    EstadoIa {
        salvar: Arc::new(salvar),
        obter: Arc::new(ObterConfigLlm::new(portas.configs.clone())),
        remover: Arc::new(RemoverConfigLlm::new(portas.configs.clone())),
    }
}

fn montar_estado_notas(pool: PgPool) -> EstadoNotas {
    let relogio: Arc<dyn Relogio> = Arc::new(RelogioSistema);
    let idempotencia = Arc::new(RepositorioIdempotenciaPostgres::new(pool.clone()));
    let operacao_unica = OperacaoUnica::new(idempotencia, relogio.clone());
    let notas: Arc<dyn RepositorioNotas> = Arc::new(RepositorioNotasPostgres::new(pool));

    EstadoNotas {
        criar: Arc::new(CriarNota::new(notas.clone(), operacao_unica, relogio.clone())),
        listar: Arc::new(ListarNotas::new(notas.clone())),
        editar: Arc::new(EditarNota::new(notas.clone(), relogio)),
        excluir: Arc::new(ExcluirNota::new(notas)),
    }
}

fn montar_estado_skills(pool: PgPool) -> EstadoSkills {
    let skills: Arc<dyn RepositorioSkills> = Arc::new(RepositorioSkillsPostgres::new(pool));

    let relogio: Arc<dyn Relogio> = Arc::new(RelogioSistema);

    EstadoSkills {
        listar: Arc::new(ListarSkills::new(skills.clone())),
        resumir: Arc::new(ResumirSkills::new(skills.clone())),
        mudar_status: Arc::new(MudarStatusSkill::new(skills.clone(), relogio.clone())),
        desfazer_status: Arc::new(DesfazerStatusSkill::new(skills, relogio)),
    }
}

fn montar_estado_bloqueios(
    pool: PgPool,
    configs: Arc<dyn RepositorioConfigsLlm>,
    gerador: Arc<GeradorComTentativas>,
) -> EstadoBloqueios {
    let repositorio: Arc<dyn RepositorioBloqueios> =
        Arc::new(RepositorioBloqueiosPostgres::new(pool.clone()));
    let tarefas: Arc<dyn RepositorioTarefasDeConselho> =
        Arc::new(RepositorioTarefasDeConselhoPostgres::new(pool.clone()));
    let relogio: Arc<dyn Relogio> = Arc::new(RelogioSistema);
    let idempotencia = Arc::new(RepositorioIdempotenciaPostgres::new(pool.clone()));
    let operacao_unica = OperacaoUnica::new(idempotencia, relogio.clone());

    EstadoBloqueios {
        listar: Arc::new(ListarBloqueios::new(repositorio.clone())),
        resolver: Arc::new(ResolverBloqueio::new(repositorio.clone(), relogio.clone())),
        resumir: Arc::new(ResumirBloqueios::new(
            repositorio.clone(),
            configs.clone(),
            relogio.clone(),
        )),
        adicionar_sugestao: Arc::new(AdicionarSugestao::new(
            repositorio.clone(),
            tarefas.clone(),
            operacao_unica,
            relogio.clone(),
        )),
        desfazer_sugestao: Arc::new(DesfazerSugestao::new(
            repositorio.clone(),
            tarefas,
            relogio.clone(),
        )),
        analisar: Arc::new(AnalisarProgresso::new(DependenciasDaAnalise {
            analises: Arc::new(RepositorioAnalisesPostgres::new(pool.clone())),
            resumir: ResumirBloqueios::new(repositorio, configs, relogio.clone()),
            detectar: DetectarBloqueios::new(gerador, prompt_bloqueios()),
            idempotencia: Arc::new(RepositorioIdempotenciaPostgres::new(pool)),
            relogio,
        })),
    }
}

fn montar_gerador(pool: PgPool, portas: &PortasIa, gerador: GeradorHttp) -> Arc<GeradorComTentativas> {
    let chaves = ObterChaveParaUso::new(portas.configs.clone(), portas.cifrador.clone());
    Arc::new(GeradorComTentativas::new(DependenciasGerador {
        chaves: Arc::new(chaves),
        configs: portas.configs.clone(),
        gerador: Arc::new(gerador),
        usos: Arc::new(RegistroUsoLlmPostgres::new(pool)),
        relogio: Arc::new(RelogioSistema),
        pausa: Arc::new(PausaTokio),
    }))
}

fn montar_estado_roadmaps(pool: PgPool, gerador: Arc<GeradorComTentativas>) -> EstadoRoadmaps {
    let consulta: Arc<dyn ConsultaRoadmaps> = Arc::new(ConsultaRoadmapsPostgres::new(pool.clone()));
    let relogio: Arc<dyn Relogio> = Arc::new(RelogioSistema);
    let roadmaps = Arc::new(RepositorioRoadmapsPostgres::new(pool.clone()));
    let gerar = GerarRoadmap::new(gerador.clone(), roadmaps, relogio.clone(), prompt_roadmap());
    let idempotencia = Arc::new(RepositorioIdempotenciaPostgres::new(pool.clone()));
    let geracao_unica = Arc::new(GeracaoUnica::new(idempotencia, relogio.clone()));
    let trilhas: Arc<dyn RepositorioTrilha> = Arc::new(RepositorioTrilhaPostgres::new(pool));
    let regenerar = RegenerarFase::new(
        GerarFase::new(gerador, relogio.clone(), prompt_fase()),
        geracao_unica.clone(),
        trilhas.clone(),
        consulta.clone(),
        relogio.clone(),
    );
    let trilha = montar_estado_trilha(trilhas, relogio);

    EstadoRoadmaps {
        solicitar: Arc::new(SolicitarRoadmap::new(gerar, geracao_unica)),
        listar: Arc::new(ListarRoadmaps::new(consulta.clone())),
        obter: Arc::new(ObterRoadmap::new(consulta)),
        regenerar: Arc::new(regenerar),
        trilha,
    }
}

fn montar_estado_trilha(trilhas: Arc<dyn RepositorioTrilha>, relogio: Arc<dyn Relogio>) -> EstadoTrilha {
    EstadoTrilha {
        aceitar: Arc::new(AceitarFase::new(trilhas.clone(), relogio.clone())),
        rejeitar: Arc::new(RejeitarFase::new(trilhas.clone(), relogio.clone())),
        concluir: Arc::new(ConcluirFase::new(trilhas.clone(), relogio.clone())),
        mudar_tarefa: Arc::new(MudarStatusTarefa::new(trilhas.clone(), relogio.clone())),
        editar: Arc::new(EditarFase::new(trilhas.clone(), relogio.clone())),
        escrever: Arc::new(EscreverFase::new(trilhas.clone(), relogio.clone())),
        reordenar: Arc::new(ReordenarFases::new(trilhas, relogio)),
    }
}

fn converter_origem_cors(origem: &str) -> Result<HeaderValue, ErroInicializacao> {
    match HeaderValue::from_str(origem) {
        Ok(valor) => Ok(valor),
        Err(_) => Err(ErroInicializacao::OrigemCorsInvalida),
    }
}
