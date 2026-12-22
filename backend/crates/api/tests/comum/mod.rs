use api::estado_app::EstadoApp;
use api::inicializacao::{ClientesLlm, montar_estado_app};
use domain::sessoes::PoliticaSessao;
use infra::configuracao::ChaveMestra;
use infra::llm::{GeradorHttp, TestadorChaveHttp};
use sqlx::PgPool;
use time::Duration;

#[allow(dead_code)]
pub fn estado(pool: PgPool, testador: TestadorChaveHttp) -> EstadoApp {
    let gerador = GeradorHttp::new();
    estado_com(pool, ClientesLlm { testador, gerador })
}

pub fn estado_com(pool: PgPool, clientes: ClientesLlm) -> EstadoApp {
    let politica = PoliticaSessao::new(Duration::hours(24), Duration::days(30));
    let chave_mestra = ChaveMestra::new([7; 32], 1);

    montar_estado_app(pool, politica, chave_mestra, clientes).unwrap()
}
