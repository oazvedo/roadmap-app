#![allow(clippy::unwrap_used)]

use application::autenticacao::portas::RepositorioUsuarios;
use application::ia::portas::{CifradorChave, RepositorioConfigsLlm};
use domain::compartilhado::UsuarioId;
use domain::ia::{ChaveApi, ChaveCifrada, ConfigLlm, EntradaConfigLlm, ProvedorLlm, StatusConfigLlm};
use domain::usuarios::{Email, HashSenha, Usuario};
use infra::configuracao::ChaveMestra;
use infra::repositorios::{RepositorioConfigsLlmPostgres, RepositorioUsuariosPostgres};
use infra::seguranca::CifradorChaveAesGcm;
use sqlx::PgPool;
use time::OffsetDateTime;

const CHAVE_ANA: &str = "sk-ant-api03-FALSAabcdefghij7f3a";
const CHAVE_NOVA: &str = "sk-ant-api03-FALSAqrstuvwxyzab1b21c";

async fn criar_usuario(pool: &PgPool, email: &str) -> UsuarioId {
    let agora = OffsetDateTime::UNIX_EPOCH;
    let usuario = Usuario::new(
        Email::new(email).unwrap(),
        HashSenha::new("hash".to_string()),
        agora,
        agora,
    );
    RepositorioUsuariosPostgres::new(pool.clone())
        .salvar(&usuario)
        .await
        .unwrap();
    usuario.id()
}

fn montar(
    usuario_id: UsuarioId,
    provedor: ProvedorLlm,
    url: Option<&str>,
    chave: &str,
) -> (ConfigLlm, ChaveCifrada) {
    let chave = ChaveApi::new(chave).unwrap();
    let entrada = EntradaConfigLlm {
        usuario_id,
        provedor,
        modelo: Some("modelo-x"),
        url_base: url,
    };
    let mut config = ConfigLlm::nova(entrada, &chave, OffsetDateTime::UNIX_EPOCH).unwrap();
    config.marcar_testada(StatusConfigLlm::Valid, OffsetDateTime::UNIX_EPOCH);
    let cifrador = CifradorChaveAesGcm::new(ChaveMestra::new([7; 32], 1));
    (config, cifrador.cifrar(&chave, usuario_id, provedor).unwrap())
}

#[sqlx::test(migrations = "../../migrations")]
async fn salva_e_busca_a_configuracao_com_o_material_cifrado(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let repositorio = RepositorioConfigsLlmPostgres::new(pool);
    let (config, cifrada) = montar(ana, ProvedorLlm::Anthropic, None, CHAVE_ANA);

    repositorio.salvar(&config, &cifrada).await.unwrap();

    let (lida, material) = repositorio.buscar_com_chave(ana).await.unwrap().unwrap();
    assert_eq!(lida.chave_mascarada().como_texto(), "sk-ant-••••7f3a");
    assert_eq!(lida.provedor(), ProvedorLlm::Anthropic);
    assert_eq!(lida.modelo(), Some("modelo-x"));
    assert_eq!(lida.status(), StatusConfigLlm::Valid);
    assert_eq!(material, cifrada);
    let sem_chave = repositorio.buscar(ana).await.unwrap().unwrap();
    assert_eq!(sem_chave.id(), config.id());
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf02_2_o_banco_guarda_so_dados_cifrados(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let repositorio = RepositorioConfigsLlmPostgres::new(pool.clone());
    let (config, cifrada) = montar(ana, ProvedorLlm::Anthropic, None, CHAVE_ANA);
    repositorio.salvar(&config, &cifrada).await.unwrap();

    let linha: (Vec<u8>, String) =
        sqlx::query_as("SELECT api_key_ciphertext, masked_key FROM llm_provider_configs")
            .fetch_one(&pool)
            .await
            .unwrap();
    let texto_completo: String = sqlx::query_scalar("SELECT row(c.*)::text FROM llm_provider_configs c")
        .fetch_one(&pool)
        .await
        .unwrap();

    assert!(
        !linha
            .0
            .windows(CHAVE_ANA.len())
            .any(|janela| janela == CHAVE_ANA.as_bytes())
    );
    assert!(!texto_completo.contains("FALSAabcdefghij"));
    assert_eq!(linha.1, "sk-ant-••••7f3a");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf02_6_salvar_de_novo_substitui_a_configuracao(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let repositorio = RepositorioConfigsLlmPostgres::new(pool.clone());
    let (antiga, cifrada_antiga) = montar(ana, ProvedorLlm::Anthropic, None, CHAVE_ANA);
    repositorio.salvar(&antiga, &cifrada_antiga).await.unwrap();

    let (nova, cifrada_nova) = montar(ana, ProvedorLlm::Openai, None, CHAVE_NOVA);
    repositorio.salvar(&nova, &cifrada_nova).await.unwrap();

    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM llm_provider_configs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(total, 1);
    let (lida, material) = repositorio.buscar_com_chave(ana).await.unwrap().unwrap();
    assert_eq!(lida.provedor(), ProvedorLlm::Openai);
    assert_eq!(lida.chave_mascarada().como_texto(), "sk-ant-••••b21c");
    assert_eq!(material, cifrada_nova);
    assert_ne!(material.texto_cifrado, cifrada_antiga.texto_cifrado);
}

#[sqlx::test(migrations = "../../migrations")]
async fn guarda_a_url_base_do_provedor_compativel(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let repositorio = RepositorioConfigsLlmPostgres::new(pool);
    let (config, cifrada) = montar(
        ana,
        ProvedorLlm::OpenaiCompatible,
        Some("https://gateway.exemplo.com/v1"),
        CHAVE_ANA,
    );

    repositorio.salvar(&config, &cifrada).await.unwrap();

    let lida = repositorio.buscar(ana).await.unwrap().unwrap();
    assert_eq!(
        lida.url_base().unwrap().como_texto(),
        "https://gateway.exemplo.com/v1"
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_rf02_5_cada_pessoa_so_ve_e_remove_a_propria_configuracao(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let bia = criar_usuario(&pool, "bia@example.com").await;
    let repositorio = RepositorioConfigsLlmPostgres::new(pool);
    let (config, cifrada) = montar(ana, ProvedorLlm::Anthropic, None, CHAVE_ANA);
    repositorio.salvar(&config, &cifrada).await.unwrap();

    assert!(repositorio.buscar(bia).await.unwrap().is_none());
    repositorio.apagar(bia).await.unwrap();
    assert!(repositorio.buscar(ana).await.unwrap().is_some());
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_02_6_apagar_remove_o_material_cifrado_e_e_idempotente(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let repositorio = RepositorioConfigsLlmPostgres::new(pool.clone());
    let (config, cifrada) = montar(ana, ProvedorLlm::Anthropic, None, CHAVE_ANA);
    repositorio.salvar(&config, &cifrada).await.unwrap();

    repositorio.apagar(ana).await.unwrap();
    repositorio.apagar(ana).await.unwrap();

    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM llm_provider_configs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(total, 0);
    assert!(repositorio.buscar_com_chave(ana).await.unwrap().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn excluir_o_usuario_apaga_a_configuracao_em_cascata(pool: PgPool) {
    let ana = criar_usuario(&pool, "ana@example.com").await;
    let repositorio = RepositorioConfigsLlmPostgres::new(pool.clone());
    let (config, cifrada) = montar(ana, ProvedorLlm::Anthropic, None, CHAVE_ANA);
    repositorio.salvar(&config, &cifrada).await.unwrap();

    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(ana.para_uuid())
        .execute(&pool)
        .await
        .unwrap();

    assert!(repositorio.buscar(ana).await.unwrap().is_none());
}
