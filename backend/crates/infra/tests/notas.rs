#![allow(clippy::unwrap_used)]

use application::autenticacao::portas::RepositorioUsuarios;
use application::compartilhado::{
    ErroRepositorio, RepositorioIdempotencia, RequisicaoIdempotente, RequisicaoPagina,
};
use application::notas::portas::RepositorioNotas;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::notas::{ConteudoNota, Nota};
use domain::usuarios::{Email, HashSenha, Usuario};
use infra::repositorios::{
    RepositorioIdempotenciaPostgres, RepositorioNotasPostgres, RepositorioUsuariosPostgres,
};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

const AGORA: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;

async fn criar_usuario(pool: &PgPool) -> UsuarioId {
    let usuario = Usuario::new(
        Email::new("ana@example.com").unwrap(),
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

fn nova_nota(usuario_id: UsuarioId) -> Nota {
    let conteudo = ConteudoNota::new("nota").unwrap();
    Nota::nova(usuario_id, conteudo, AGORA.date(), AGORA).unwrap()
}

async fn reservar(pool: &PgPool, usuario_id: UsuarioId) -> ChaveIdempotencia {
    let requisicao = RequisicaoIdempotente {
        usuario_id,
        chave: ChaveIdempotencia::from(Uuid::new_v4()),
        metodo: "POST".to_string(),
        caminho: "/notes".to_string(),
        hash_do_corpo: "a".repeat(64),
    };
    RepositorioIdempotenciaPostgres::new(pool.clone())
        .reservar(&requisicao, AGORA)
        .await
        .unwrap();
    requisicao.chave
}

async fn criar_roadmap(pool: &PgPool, usuario_id: UsuarioId, status: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO roadmaps (id, user_id, target_role, current_job_role, status,
            prompt_version, provider, model, created_at, updated_at)
         VALUES (gen_random_uuid(), $1, 'Tech Lead', 'Dev', $2, 'v1', 'xai', 'm', now(), now())
         RETURNING id",
    )
    .bind(usuario_id.para_uuid())
    .bind(status)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_nota_fica_ligada_ao_roadmap_ativo_e_sobrevive_a_ele(pool: PgPool) {
    let usuario_id = criar_usuario(&pool).await;
    let repositorio = RepositorioNotasPostgres::new(pool.clone());
    criar_roadmap(&pool, usuario_id, "draft").await;
    let sem_ativo = nova_nota(usuario_id);
    let chave = reservar(&pool, usuario_id).await;
    repositorio.salvar(&sem_ativo, chave).await.unwrap();
    let ativo = criar_roadmap(&pool, usuario_id, "active").await;
    let com_ativo = nova_nota(usuario_id);
    let chave = reservar(&pool, usuario_id).await;
    repositorio.salvar(&com_ativo, chave).await.unwrap();

    let consulta = "SELECT roadmap_id FROM notes WHERE id = $1";
    for (nota, esperado) in [(&sem_ativo, None), (&com_ativo, Some(ativo))] {
        let roadmap_id: Option<Uuid> = sqlx::query_scalar(consulta)
            .bind(nota.id().para_uuid())
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(roadmap_id, esperado);
    }
    sqlx::query("DELETE FROM roadmaps").execute(&pool).await.unwrap();
    let pagina = RequisicaoPagina::new(1, 10).unwrap();
    let notas = repositorio.listar(usuario_id, pagina).await.unwrap();
    assert_eq!(notas.total_de_itens, 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn sem_chave_em_processamento_a_nota_nao_e_gravada(pool: PgPool) {
    let usuario_id = criar_usuario(&pool).await;
    let repositorio = RepositorioNotasPostgres::new(pool.clone());
    let chave = ChaveIdempotencia::from(Uuid::new_v4());

    let resultado = repositorio.salvar(&nova_nota(usuario_id), chave).await;

    assert_eq!(resultado, Err(ErroRepositorio::Conflito));
    let pagina = RequisicaoPagina::new(1, 10).unwrap();
    let notas = repositorio.listar(usuario_id, pagina).await.unwrap();
    assert_eq!(notas.total_de_itens, 0);
}
