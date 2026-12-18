#![allow(clippy::unwrap_used)]

use application::autenticacao::portas::{RepositorioBloqueiosLogin, RepositorioSessoes, RepositorioUsuarios};
use application::compartilhado::ErroRepositorio;
use domain::sessoes::{HashTokenSessao, PoliticaSessao, Sessao};
use domain::usuarios::{Email, HashSenha, Usuario};
use infra::repositorios::{
    RepositorioBloqueiosLoginPostgres, RepositorioSessoesPostgres, RepositorioUsuariosPostgres,
};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

fn email(texto: &str) -> Email {
    Email::new(texto).unwrap()
}

fn usuario(texto: &str) -> Usuario {
    let agora = OffsetDateTime::UNIX_EPOCH;
    Usuario::new(email(texto), HashSenha::new("hash".to_string()), agora, agora)
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_01_1_email_e_unico(pool: PgPool) {
    let repositorio = RepositorioUsuariosPostgres::new(pool);
    let ana = usuario("ana@example.com");
    repositorio.salvar(&ana).await.unwrap();

    let repetido = repositorio.salvar(&usuario("ana@example.com")).await;

    assert_eq!(repetido.unwrap_err(), ErroRepositorio::Conflito);
    let salvo = repositorio.buscar_por_email(&email("ana@example.com")).await;
    assert_eq!(salvo.unwrap().unwrap().id(), ana.id());
    let por_id = repositorio.buscar_por_id(ana.id()).await;
    assert_eq!(por_id.unwrap().unwrap().email(), ana.email());
}

#[sqlx::test(migrations = "../../migrations")]
async fn sessao_so_e_alterada_pelo_dono(pool: PgPool) {
    let usuarios = RepositorioUsuariosPostgres::new(pool.clone());
    let sessoes = RepositorioSessoesPostgres::new(pool);
    let (ana, bia) = (usuario("ana@example.com"), usuario("bia@example.com"));
    usuarios.salvar(&ana).await.unwrap();
    usuarios.salvar(&bia).await.unwrap();

    let inicio = OffsetDateTime::UNIX_EPOCH;
    let politica = PoliticaSessao::new(Duration::hours(24), Duration::days(30));
    let hash = HashTokenSessao::new([1; 32]);
    let mut sessao = Sessao::new(ana.id(), hash, inicio, &politica);
    sessoes.salvar(&sessao).await.unwrap();

    sessoes.apagar(sessao.id(), bia.id()).await.unwrap();
    sessao.renovar(inicio + Duration::hours(2), &politica);
    sessoes.atualizar_validade(&sessao).await.unwrap();
    let salva = sessoes.buscar_por_hash(hash).await.unwrap().unwrap();
    assert_eq!(salva.expira_em(), inicio + Duration::hours(26));

    let vencimento = inicio + Duration::hours(26);
    sessoes.apagar_vencidas(ana.id(), vencimento).await.unwrap();
    assert!(sessoes.buscar_por_hash(hash).await.unwrap().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_01_4_tentativas_simultaneas_respeitam_o_limite(pool: PgPool) {
    let repositorio = RepositorioBloqueiosLoginPostgres::new(pool.clone());
    let ana = email("ana@example.com");
    let agora = OffsetDateTime::UNIX_EPOCH;

    let (a, b, c, d, e, f, g) = tokio::join!(
        repositorio.registrar_tentativa(&ana, agora),
        repositorio.registrar_tentativa(&ana, agora),
        repositorio.registrar_tentativa(&ana, agora),
        repositorio.registrar_tentativa(&ana, agora),
        repositorio.registrar_tentativa(&ana, agora),
        repositorio.registrar_tentativa(&ana, agora),
        repositorio.registrar_tentativa(&ana, agora),
    );

    let mut liberadas = 0;
    for resultado in [a, b, c, d, e, f, g] {
        if resultado.unwrap() {
            liberadas += 1;
        }
    }
    assert_eq!(liberadas, 5);

    repositorio.apagar(&ana).await.unwrap();
    assert!(repositorio.registrar_tentativa(&ana, agora).await.unwrap());
}
