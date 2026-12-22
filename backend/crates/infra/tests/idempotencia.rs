#![allow(clippy::unwrap_used)]

use application::autenticacao::portas::RepositorioUsuarios;
use application::compartilhado::{
    LIMITE_DO_PROCESSAMENTO, RepositorioIdempotencia, RequisicaoIdempotente, Reserva, VALIDADE_DA_CHAVE,
};
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::usuarios::{Email, HashSenha, Usuario};
use infra::repositorios::{RepositorioIdempotenciaPostgres, RepositorioUsuariosPostgres};
use serde_json::json;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const AGORA: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;

async fn criar_usuario(pool: &PgPool, email: &str) -> UsuarioId {
    let usuario = Usuario::new(
        Email::new(email).unwrap(),
        HashSenha::new("hash".to_string()),
        AGORA,
        AGORA,
    );
    RepositorioUsuariosPostgres::new(pool.clone())
        .salvar(&usuario)
        .await
        .unwrap();
    usuario.id()
}

async fn preparar(pool: &PgPool) -> (RepositorioIdempotenciaPostgres, RequisicaoIdempotente) {
    let requisicao = RequisicaoIdempotente {
        usuario_id: criar_usuario(pool, "ana@example.com").await,
        chave: ChaveIdempotencia::from(Uuid::new_v4()),
        metodo: "POST".to_string(),
        caminho: "/roadmaps".to_string(),
        hash_do_corpo: "a".repeat(64),
    };
    (RepositorioIdempotenciaPostgres::new(pool.clone()), requisicao)
}

async fn concluir(pool: &PgPool) {
    sqlx::query(
        "UPDATE idempotency_keys SET status = 'completed', response_status = 201, response_body = '{\"id\": 1}'",
    )
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn repetir_durante_o_processamento_nao_executa_de_novo(pool: PgPool) {
    let (repositorio, requisicao) = preparar(&pool).await;

    let primeira = repositorio.reservar(&requisicao, AGORA).await.unwrap();
    let segunda = repositorio.reservar(&requisicao, AGORA).await.unwrap();

    assert_eq!(primeira, Reserva::Nova);
    assert_eq!(segunda, Reserva::EmAndamento);
}

#[sqlx::test(migrations = "../../migrations")]
async fn requisicoes_simultaneas_so_uma_executa(pool: PgPool) {
    let (repositorio, requisicao) = preparar(&pool).await;

    let (a, b, c) = tokio::join!(
        repositorio.reservar(&requisicao, AGORA),
        repositorio.reservar(&requisicao, AGORA),
        repositorio.reservar(&requisicao, AGORA),
    );

    let mut novas = 0;
    for reserva in [a, b, c] {
        novas += usize::from(reserva.unwrap() == Reserva::Nova);
    }
    assert_eq!(novas, 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf03_1_repetir_depois_de_concluida_devolve_a_resposta(pool: PgPool) {
    let (repositorio, requisicao) = preparar(&pool).await;
    repositorio.reservar(&requisicao, AGORA).await.unwrap();
    concluir(&pool).await;

    repositorio
        .liberar(requisicao.usuario_id, requisicao.chave)
        .await
        .unwrap();
    let repetida = repositorio
        .reservar(&requisicao, AGORA + LIMITE_DO_PROCESSAMENTO)
        .await
        .unwrap();

    let resposta = json!({ "id": 1 });
    assert_eq!(repetida, Reserva::Concluida { resposta });
}

#[sqlx::test(migrations = "../../migrations")]
async fn mesma_chave_com_outro_corpo_e_recusada(pool: PgPool) {
    let (repositorio, requisicao) = preparar(&pool).await;
    repositorio.reservar(&requisicao, AGORA).await.unwrap();
    let mut outra = requisicao.clone();
    outra.hash_do_corpo = "b".repeat(64);

    let durante = repositorio.reservar(&outra, AGORA).await.unwrap();
    let depois = repositorio
        .reservar(&outra, AGORA + LIMITE_DO_PROCESSAMENTO)
        .await
        .unwrap();

    assert_eq!(durante, Reserva::RequisicaoDiferente);
    assert_eq!(depois, Reserva::RequisicaoDiferente);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf03_7_chave_liberada_depois_de_uma_falha_executa_de_novo(pool: PgPool) {
    let (repositorio, requisicao) = preparar(&pool).await;
    repositorio.reservar(&requisicao, AGORA).await.unwrap();

    repositorio
        .liberar(requisicao.usuario_id, requisicao.chave)
        .await
        .unwrap();

    let repetida = repositorio.reservar(&requisicao, AGORA).await.unwrap();
    assert_eq!(repetida, Reserva::Nova);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf03_7_chave_de_requisicao_descartada_e_liberada_em_segundo_plano(pool: PgPool) {
    let (repositorio, requisicao) = preparar(&pool).await;
    repositorio.reservar(&requisicao, AGORA).await.unwrap();

    repositorio.liberar_em_segundo_plano(requisicao.usuario_id, requisicao.chave);

    let mut repetida = Reserva::EmAndamento;
    for _ in 0..50 {
        repetida = repositorio.reservar(&requisicao, AGORA).await.unwrap();
        if repetida == Reserva::Nova {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(repetida, Reserva::Nova);
}

#[sqlx::test(migrations = "../../migrations")]
async fn processamento_abandonado_pode_ser_retomado_uma_vez(pool: PgPool) {
    let (repositorio, requisicao) = preparar(&pool).await;
    repositorio.reservar(&requisicao, AGORA).await.unwrap();
    let quase = AGORA + LIMITE_DO_PROCESSAMENTO - Duration::SECOND;
    let vencido = AGORA + LIMITE_DO_PROCESSAMENTO;

    assert_eq!(
        repositorio.reservar(&requisicao, quase).await.unwrap(),
        Reserva::EmAndamento
    );
    assert_eq!(
        repositorio.reservar(&requisicao, vencido).await.unwrap(),
        Reserva::Nova
    );
    assert_eq!(
        repositorio.reservar(&requisicao, vencido).await.unwrap(),
        Reserva::EmAndamento
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn resposta_salva_vence_em_24_horas(pool: PgPool) {
    let (repositorio, requisicao) = preparar(&pool).await;
    repositorio.reservar(&requisicao, AGORA).await.unwrap();
    concluir(&pool).await;

    let depois = repositorio
        .reservar(&requisicao, AGORA + VALIDADE_DA_CHAVE)
        .await
        .unwrap();

    assert_eq!(depois, Reserva::Nova);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_mesma_chave_de_outra_pessoa_e_independente(pool: PgPool) {
    let (repositorio, requisicao) = preparar(&pool).await;
    repositorio.reservar(&requisicao, AGORA).await.unwrap();
    concluir(&pool).await;
    let mut de_bia = requisicao.clone();
    de_bia.usuario_id = criar_usuario(&pool, "bia@example.com").await;

    let reserva = repositorio.reservar(&de_bia, AGORA).await.unwrap();

    assert_eq!(reserva, Reserva::Nova);
}
