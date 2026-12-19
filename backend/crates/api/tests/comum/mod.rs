use api::estado_app::EstadoApp;
use api::inicializacao::montar_estado_app;
use domain::sessoes::PoliticaSessao;
use infra::configuracao::ChaveMestra;
use infra::llm::TestadorChaveHttp;
use sqlx::PgPool;
use time::Duration;

pub fn estado(pool: PgPool, testador: TestadorChaveHttp) -> EstadoApp {
    let politica = PoliticaSessao::new(Duration::hours(24), Duration::days(30));
    let chave_mestra = ChaveMestra::new([7; 32], 1);

    montar_estado_app(pool, politica, chave_mestra, testador).unwrap()
}
