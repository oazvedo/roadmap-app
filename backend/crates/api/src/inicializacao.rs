use std::net::SocketAddr;
use std::sync::Arc;

use application::autenticacao::casos_de_uso::{AbrirSessao, BuscarUsuarioDaSessao, Cadastrar, Entrar, Sair};
use application::autenticacao::portas::{
    GeradorTokenSessao, HasherSenha, RepositorioBloqueiosLogin, RepositorioSessoes, RepositorioUsuarios,
};
use application::compartilhado::{ErroAplicacao, Relogio};
use application::ia::casos_de_uso::{ObterConfigLlm, RemoverConfigLlm, SalvarConfigLlm};
use application::ia::portas::{CifradorChave, RepositorioConfigsLlm, TestadorChaveLlm};
use application::roadmaps::casos_de_uso::{ListarRoadmaps, ObterRoadmap};
use application::roadmaps::portas::ConsultaRoadmaps;
use application::saude::casos_de_uso::verificar_saude::VerificarSaude;
use application::saude::portas::VerificadorBanco;
use axum::http::HeaderValue;
use domain::sessoes::PoliticaSessao;
use infra::banco;
use infra::configuracao::{ChaveMestra, Configuracao, ErroConfiguracao};
use infra::llm::TestadorChaveHttp;
use infra::relogio::RelogioSistema;
use infra::repositorios::{
    ConsultaRoadmapsPostgres, RepositorioBloqueiosLoginPostgres, RepositorioConfigsLlmPostgres,
    RepositorioSessoesPostgres, RepositorioUsuariosPostgres,
};
use infra::saude::VerificadorBancoPostgres;
use infra::seguranca::{CifradorChaveAesGcm, GeradorTokenSessaoSistema, HasherSenhaArgon2};
use sqlx::PgPool;
use sqlx::migrate::MigrateError;
use time::Duration;
use tokio::net::TcpListener;

use crate::estado_app::{EstadoApp, EstadoIa, EstadoRoadmaps};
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

pub async fn iniciar_servidor() -> Result<(), ErroInicializacao> {
    let configuracao = Configuracao::carregar()?;
    let pool = banco::criar_pool(&configuracao.url_banco)?;
    let origem_cors = converter_origem_cors(&configuracao.origem_cors_permitida)?;
    banco::aplicar_migrations(&pool).await?;

    let politica = PoliticaSessao::new(
        Duration::hours(configuracao.horas_validade_sessao.into()),
        Duration::days(configuracao.dias_limite_sessao.into()),
    );
    let testador = TestadorChaveHttp::new();
    let estado = montar_estado_app(pool, politica, configuracao.chave_mestra, testador)?;
    let app = rotas::montar_rotas(estado, origem_cors);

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
    testador: TestadorChaveHttp,
) -> Result<EstadoApp, ErroInicializacao> {
    let ia = montar_estado_ia(pool.clone(), chave_mestra, testador);
    let roadmaps = montar_estado_roadmaps(pool.clone());
    let relogio: Arc<dyn Relogio> = Arc::new(RelogioSistema);
    let hasher: Arc<dyn HasherSenha> = Arc::new(HasherSenhaArgon2::new()?);
    let gerador: Arc<dyn GeradorTokenSessao> = Arc::new(GeradorTokenSessaoSistema);
    let usuarios: Arc<dyn RepositorioUsuarios> = Arc::new(RepositorioUsuariosPostgres::new(pool.clone()));
    let sessoes: Arc<dyn RepositorioSessoes> = Arc::new(RepositorioSessoesPostgres::new(pool.clone()));
    let bloqueios: Arc<dyn RepositorioBloqueiosLogin> =
        Arc::new(RepositorioBloqueiosLoginPostgres::new(pool.clone()));
    let verificador_banco: Arc<dyn VerificadorBanco> = Arc::new(VerificadorBancoPostgres::new(pool));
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
    })
}

fn montar_estado_ia(pool: PgPool, chave_mestra: ChaveMestra, testador: TestadorChaveHttp) -> EstadoIa {
    let configs: Arc<dyn RepositorioConfigsLlm> = Arc::new(RepositorioConfigsLlmPostgres::new(pool));
    let cifrador: Arc<dyn CifradorChave> = Arc::new(CifradorChaveAesGcm::new(chave_mestra));
    let testador: Arc<dyn TestadorChaveLlm> = Arc::new(testador);
    let relogio: Arc<dyn Relogio> = Arc::new(RelogioSistema);
    let salvar = SalvarConfigLlm::new(configs.clone(), cifrador, testador, relogio);

    EstadoIa {
        salvar: Arc::new(salvar),
        obter: Arc::new(ObterConfigLlm::new(configs.clone())),
        remover: Arc::new(RemoverConfigLlm::new(configs)),
    }
}

fn montar_estado_roadmaps(pool: PgPool) -> EstadoRoadmaps {
    let consulta: Arc<dyn ConsultaRoadmaps> = Arc::new(ConsultaRoadmapsPostgres::new(pool));

    EstadoRoadmaps {
        listar: Arc::new(ListarRoadmaps::new(consulta.clone())),
        obter: Arc::new(ObterRoadmap::new(consulta)),
    }
}

fn converter_origem_cors(origem: &str) -> Result<HeaderValue, ErroInicializacao> {
    match HeaderValue::from_str(origem) {
        Ok(valor) => Ok(valor),
        Err(_) => Err(ErroInicializacao::OrigemCorsInvalida),
    }
}
