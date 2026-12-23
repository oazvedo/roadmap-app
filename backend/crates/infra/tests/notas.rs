#![allow(clippy::unwrap_used)]

use application::autenticacao::portas::RepositorioUsuarios;
use application::compartilhado::{
    ErroRepositorio, RepositorioIdempotencia, RequisicaoIdempotente, RequisicaoPagina,
};
use application::notas::portas::RepositorioNotas;
use domain::compartilhado::{ChaveIdempotencia, UsuarioId};
use domain::notas::{ConteudoNota, Nota};
use domain::roadmaps::TarefaId;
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
    let notas = repositorio.listar(usuario_id, None, pagina).await.unwrap();
    assert_eq!(notas.total_de_itens, 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn sem_chave_em_processamento_a_nota_nao_e_gravada(pool: PgPool) {
    let usuario_id = criar_usuario(&pool).await;
    let repositorio = RepositorioNotasPostgres::new(pool.clone());
    let chave = ChaveIdempotencia::from(Uuid::new_v4());

    let resultado = repositorio.salvar(&nova_nota(usuario_id), chave).await;

    assert_eq!(resultado, Err(ErroRepositorio::Conflito.into()));
    let pagina = RequisicaoPagina::new(1, 10).unwrap();
    let notas = repositorio.listar(usuario_id, None, pagina).await.unwrap();
    assert_eq!(notas.total_de_itens, 0);
}

async fn criar_tarefa(pool: &PgPool, roadmap_id: Uuid) -> TarefaId {
    let id: Uuid = sqlx::query_scalar(
        "WITH fase AS (
            INSERT INTO phases (id, roadmap_id, order_index, title, objective, generated_by,
                created_at, updated_at)
            VALUES (gen_random_uuid(), $1, 1, 'Fase', 'Objetivo', 'ai', now(), now())
            RETURNING id
         )
         INSERT INTO tasks (id, phase_id, order_index, title, type, created_at, updated_at)
         SELECT gen_random_uuid(), id, 1, 'Tarefa', 'study', now(), now() FROM fase
         RETURNING id",
    )
    .bind(roadmap_id)
    .fetch_one(pool)
    .await
    .unwrap();
    TarefaId::from(id)
}

#[sqlx::test(migrations = "../../migrations")]
async fn o_roadmap_da_nota_e_o_das_tarefas_ligadas(pool: PgPool) {
    let usuario_id = criar_usuario(&pool).await;
    let repositorio = RepositorioNotasPostgres::new(pool.clone());
    criar_roadmap(&pool, usuario_id, "active").await;
    let rascunho = criar_roadmap(&pool, usuario_id, "draft").await;
    let tarefa = criar_tarefa(&pool, rascunho).await;
    let mut nota = nova_nota(usuario_id);
    nota.ligar_tarefas(&[tarefa]);
    let chave = reservar(&pool, usuario_id).await;

    repositorio.salvar(&nota, chave).await.unwrap();

    let roadmap_id: Option<Uuid> = sqlx::query_scalar("SELECT roadmap_id FROM notes WHERE id = $1")
        .bind(nota.id().para_uuid())
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(roadmap_id, Some(rascunho));
}

#[sqlx::test(migrations = "../../migrations")]
async fn excluir_a_tarefa_desfaz_o_vinculo_e_mantem_a_nota(pool: PgPool) {
    let usuario_id = criar_usuario(&pool).await;
    let repositorio = RepositorioNotasPostgres::new(pool.clone());
    let roadmap_id = criar_roadmap(&pool, usuario_id, "active").await;
    let mut nota = nova_nota(usuario_id);
    nota.ligar_tarefas(&[criar_tarefa(&pool, roadmap_id).await]);
    let chave = reservar(&pool, usuario_id).await;
    repositorio.salvar(&nota, chave).await.unwrap();

    sqlx::query("DELETE FROM tasks").execute(&pool).await.unwrap();

    let lida = repositorio.buscar(usuario_id, nota.id()).await.unwrap().unwrap();
    assert!(lida.tarefas.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn ca_05_1_no_mesmo_dia_a_mais_recente_vem_primeiro(pool: PgPool) {
    let usuario_id = criar_usuario(&pool).await;
    // Os ids vão na ordem contrária à de criação, e as duas últimas empatam no horário.
    let notas = [
        (4_u128, "2026-12-20", "08:00"),
        (1, "2026-12-20", "10:00"),
        (2, "2026-12-20", "09:00"),
        (3, "2026-12-20", "09:00"),
        (5, "2026-12-19", "23:00"),
    ];
    for (id, data, hora) in notas {
        sqlx::query(
            "INSERT INTO notes (id, user_id, content, note_date, created_at, updated_at)
             VALUES ($1, $2, 'nota', $3::date, $4::timestamptz, $4::timestamptz)",
        )
        .bind(Uuid::from_u128(id))
        .bind(usuario_id.para_uuid())
        .bind(data)
        .bind(format!("2026-12-20 {hora}:00+00"))
        .execute(&pool)
        .await
        .unwrap();
    }
    let repositorio = RepositorioNotasPostgres::new(pool);

    let pagina = RequisicaoPagina::new(1, 10).unwrap();
    let listadas = repositorio.listar(usuario_id, None, pagina).await.unwrap();

    let mut ids = Vec::new();
    for nota in listadas.itens {
        ids.push(nota.id.as_u128());
    }
    assert_eq!(ids, [1, 3, 2, 4, 5]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_edicao_so_troca_o_roadmap_quando_liga_uma_tarefa(pool: PgPool) {
    let usuario_id = criar_usuario(&pool).await;
    let repositorio = RepositorioNotasPostgres::new(pool.clone());
    let ativo = criar_roadmap(&pool, usuario_id, "active").await;
    let rascunho = criar_roadmap(&pool, usuario_id, "draft").await;
    let tarefa = criar_tarefa(&pool, rascunho).await;
    let mut nota = nova_nota(usuario_id);
    let chave = reservar(&pool, usuario_id).await;
    repositorio.salvar(&nota, chave).await.unwrap();

    for (tarefas, esperado) in [(vec![], ativo), (vec![tarefa], rascunho), (vec![], rascunho)] {
        let conteudo = ConteudoNota::new("editada").unwrap();
        nota.editar(conteudo, AGORA.date(), &tarefas, AGORA).unwrap();
        repositorio.atualizar(&nota).await.unwrap();

        let roadmap_id: Option<Uuid> = sqlx::query_scalar("SELECT roadmap_id FROM notes")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(roadmap_id, Some(esperado));
    }
}
