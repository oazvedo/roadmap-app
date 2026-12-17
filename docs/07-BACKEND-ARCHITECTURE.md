# 07 — Arquitetura do Backend (Rust)

> Decisões registradas em [ADR-0001](./adr/0001-stack.md) (stack) e [ADR-0002](./adr/0002-idioma-do-codigo.md) (código em português).
> Objetivo deste documento: qualquer dev **júnior ou pleno em início** deve conseguir abrir o código, achar onde cada coisa fica e entender o que um arquivo faz sem precisar conhecer truques avançados de Rust.

## 1. Stack

| Item | Escolha | Por quê |
|---|---|---|
| Linguagem | Rust (edição 2024, toolchain stable fixada em `rust-toolchain.toml`) | Segurança de memória, tipos fortes, ótimo para regras críticas (BYOK, parser de LLM) |
| HTTP | `axum` + `tokio` | Simples, sem macros mágicas nas rotas, ecossistema `tower` |
| Banco | PostgreSQL via `sqlx` (queries SQL escritas à mão, checadas em compilação) | SQL explícito é mais legível que ORM; migrations versionadas |
| Serialização | `serde` / `serde_json` (só na camada `api` e nos adapters da `infra`) | |
| Erros | `thiserror` | Enums de erro com mensagens claras, sem boilerplate |
| Logs | `tracing` + `tracing-subscriber` (JSON) | RNF-18 |
| Validação de schema de LLM | `jsonschema` | RNF-13 |
| Cliente HTTP (LLM, evidências) | `reqwest` | |
| Criptografia | `aes-gcm`, `rand` | RNF-01 |
| Hash de senha | `argon2` (Argon2id) | RF-01 |
| Traits assíncronas | `async-trait` | Permite `Arc<dyn Trait>` de forma legível |
| Testes | `cargo test`, `#[sqlx::test]`, `cucumber` (BDD) | ver §8 |

## 2. Camadas

Quatro camadas, cada uma é um **crate** do workspace. O compilador impede dependências proibidas: se `domain` não lista `sqlx` no `Cargo.toml`, ninguém consegue usar banco no domínio.

```text
          ┌──────────┐
          │   api    │  HTTP: rotas, handlers, requisição/resposta, autenticação, mapeamento de erros
          └────┬─────┘
               │ chama casos de uso
          ┌────▼──────────┐
          │  application  │  casos de uso, DTOs, portas (traits), paginação, regras de orquestração
          └────┬──────────┘
               │ usa entidades e regras
          ┌────▼─────┐
          │  domain  │  entidades, value objects, enums de status, regras de negócio puras
          └──────────┘

          ┌──────────┐
          │  infra   │  implementa as portas: Postgres (sqlx), provedores de LLM, cripto, hash, relógio
          └──────────┘
```

| Crate | Pode depender de | Não pode depender de |
|---|---|---|
| `domain` | `std`, `uuid`, `chrono`, `thiserror` | qualquer outro crate do projeto; `sqlx`, `axum`, `serde`, `reqwest`, `tokio` |
| `application` | `domain`, `async-trait`, `thiserror`, `uuid`, `chrono` | `infra`, `api`, `sqlx`, `axum`, `reqwest` |
| `infra` | `application`, `domain`, `sqlx`, `reqwest`, `aes-gcm`, `argon2`, `serde` | `api` |
| `api` | `application`, `domain`, `infra` (só no `inicializacao.rs`), `axum`, `serde` | — |

**Regra de ouro:** as dependências apontam para dentro (`api → application → domain`). A `infra` implementa as traits (portas) declaradas na `application`. Só o `inicializacao.rs` da `api` conhece a `infra`, para montar os objetos (composição / injeção de dependência).

> Os nomes dos quatro crates (`api`, `application`, `domain`, `infra`) seguem os nomes de camada definidos no início do projeto. Todo o resto (módulos, tipos, funções, variáveis) é em português (§6).

## 3. Estrutura de pastas

```text
backend/
  Cargo.toml                    # workspace + [workspace.lints]
  rust-toolchain.toml
  clippy.toml
  migrations/                   # SQL do sqlx: 0001_criar_usuarios.sql, ...
  .sqlx/                        # metadados do modo offline do sqlx (gerado, versionado)
  crates/
    domain/
      src/
        lib.rs
        compartilhado/          # ids (UsuarioId, RoadmapId...), erros comuns
        usuarios/
        sessoes/
        byok/
        roadmaps/               # roadmap.rs, fase.rs, tarefa.rs, status_roadmap.rs, status_fase.rs, erros.rs
        notas/
        skills/
        bloqueios/
        entrevistas/
        portfolio/
    application/
      src/
        lib.rs
        compartilhado/          # paginacao.rs, erro_aplicacao.rs, relogio.rs (porta)
        llm/                    # porta ProvedorLlm, ErroLlm, parser/validador de saída (RNF-13/14)
        roadmaps/
          portas.rs             # trait RepositorioRoadmaps
          dtos.rs               # EntradaGerarRoadmap, SaidaRoadmap...
          casos_de_uso/
            gerar_roadmap.rs
            aceitar_fase.rs
            listar_roadmaps.rs
        notas/ ...
    infra/
      src/
        lib.rs
        configuracao.rs         # lê variáveis de ambiente
        banco/                  # pool, transações
        repositorios/           # repositorio_notas_postgres.rs, ...
        llm/                    # provedor_anthropic.rs, provedor_openai.rs, provedor_compativel_openai.rs
        cripto/                 # cifrador_aes_gcm.rs, mascaramento_chave.rs (módulo crítico)
        seguranca/              # hasher_senha_argon2.rs, protecao_ssrf.rs
        relogio.rs              # RelogioSistema
    api/
      src/
        main.rs                 # só chama a inicialização e sobe o servidor
        inicializacao.rs        # composição: cria repositórios, casos de uso e EstadoApp
        estado_app.rs
        rotas.rs
        erros.rs                # ErroAplicacao -> resposta HTTP
        extratores/             # UsuarioAutenticado, Paginacao, ChaveIdempotencia
        middlewares/            # id_requisicao, idempotencia, limite_requisicoes
        endpoints/
          roadmaps/
            handlers.rs
            requisicoes.rs      # structs com serde::Deserialize
            respostas.rs        # structs com serde::Serialize
      tests/                    # testes de integração HTTP + banco
```

**Organização dentro de cada camada:** por feature (`roadmaps/`, `notas/`...), espelhando os RFs e as features do frontend (ver [08](./08-FRONTEND-ARCHITECTURE.md)). Cada pasta de feature tem um `mod.rs` que declara e reexporta o que é público.

## 4. O que fica em cada camada

### 4.1 `domain`

- Entidades com campos **privados** e métodos que garantem as regras. Nunca expor um `pub status` que qualquer um pode trocar.
- Value objects com construtor que valida (`CargoAlvo::new`, `ConteudoNota::new`, `Email::new`). Se o valor existe, ele é válido.
- Enums de status com as transições das máquinas de estado de [04-DATA-MODEL.md §4](./04-DATA-MODEL.md).
- Funções puras, sem `async`, sem I/O. Fácil de testar com TDD.

```rust
/// Status de uma fase do roadmap (04-DATA-MODEL §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusFase {
    Proposta,
    Aceita,
    EmAndamento,
    Concluida,
    Rejeitada,
}

pub struct Fase {
    id: FaseId,
    ordem: u16,
    titulo: String,
    status: StatusFase,
    aceita_em: Option<DateTime<Utc>>,
}

impl Fase {
    /// RF-04: só uma fase proposta pode ser aceita.
    pub fn aceitar(&mut self, agora: DateTime<Utc>) -> Result<(), ErroRoadmap> {
        if self.status != StatusFase::Proposta {
            return Err(ErroRoadmap::FaseNaoEstaProposta);
        }

        self.status = StatusFase::Aceita;
        self.aceita_em = Some(agora);
        Ok(())
    }

    pub fn foi_aceita(&self) -> bool {
        match self.status {
            StatusFase::Aceita => true,
            StatusFase::EmAndamento => true,
            StatusFase::Concluida => true,
            StatusFase::Proposta => false,
            StatusFase::Rejeitada => false,
        }
    }
}
```

### 4.2 `application`

- **Um caso de uso = um arquivo = uma struct** com um método `executar`. Nome no infinitivo: `GerarRoadmap`, `AceitarFase`, `CriarNota`.
- **Portas** são traits (`RepositorioRoadmaps`, `ProvedorLlm`, `CifradorChave`, `HasherSenha`, `Relogio`, `ArmazemIdempotencia`). A `application` declara, a `infra` implementa.
- Dependências entram pelo construtor como `Arc<dyn Trait>` (injeção de dependência, princípio D do SOLID).
- DTOs de entrada e saída (`EntradaCriarNota`, `SaidaNota`) são structs simples, **sem** `serde` (a `api` faz a conversão para JSON).
- Todo método de repositório recebe o `UsuarioId` do usuário autenticado (RNF-09). Não existe `buscar_por_id(id)` sem usuário.

```rust
#[async_trait]
pub trait RepositorioNotas: Send + Sync {
    async fn salvar(&self, nota: &Nota, ids_tarefas: &[TarefaId]) -> Result<(), ErroRepositorio>;
    async fn listar_do_usuario(
        &self,
        usuario_id: UsuarioId,
        pagina: &RequisicaoPagina,
    ) -> Result<ResultadoPaginado<Nota>, ErroRepositorio>;
}

#[async_trait]
pub trait RepositorioTarefas: Send + Sync {
    async fn pertence_ao_usuario(&self, tarefa_id: TarefaId, usuario_id: UsuarioId) -> Result<bool, ErroRepositorio>;
}

pub struct EntradaCriarNota {
    pub usuario_id: UsuarioId,
    pub conteudo: String,
    pub data_nota: NaiveDate,
    pub ids_tarefas: Vec<TarefaId>,
}

/// RF-05: registra uma nota diária, opcionalmente vinculada a tarefas.
pub struct CriarNota {
    repositorio_notas: Arc<dyn RepositorioNotas>,
    repositorio_tarefas: Arc<dyn RepositorioTarefas>,
    relogio: Arc<dyn Relogio>,
}

impl CriarNota {
    pub fn new(
        repositorio_notas: Arc<dyn RepositorioNotas>,
        repositorio_tarefas: Arc<dyn RepositorioTarefas>,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        Self { repositorio_notas, repositorio_tarefas, relogio }
    }

    pub async fn executar(&self, entrada: EntradaCriarNota) -> Result<SaidaNota, ErroAplicacao> {
        let conteudo = ConteudoNota::new(entrada.conteudo)?;
        self.garantir_tarefas_do_usuario(entrada.usuario_id, &entrada.ids_tarefas).await?;

        let nota = Nota::new(entrada.usuario_id, conteudo, entrada.data_nota, self.relogio.agora());
        self.repositorio_notas.salvar(&nota, &entrada.ids_tarefas).await?;

        Ok(SaidaNota::a_partir_de(&nota))
    }

    /// CA-05.3: não é possível vincular nota a tarefa de outro usuário.
    async fn garantir_tarefas_do_usuario(
        &self,
        usuario_id: UsuarioId,
        ids_tarefas: &[TarefaId],
    ) -> Result<(), ErroAplicacao> {
        for tarefa_id in ids_tarefas {
            let pertence = self.repositorio_tarefas.pertence_ao_usuario(*tarefa_id, usuario_id).await?;
            if !pertence {
                return Err(ErroAplicacao::NaoEncontrado(TipoRecurso::Tarefa));
            }
        }
        Ok(())
    }
}
```

### 4.3 `infra`

- Implementa as portas. Um arquivo por implementação: `RepositorioNotasPostgres`, `ProvedorAnthropic`, `CifradorAesGcm`.
- SQL escrito à mão com `sqlx::query_as!` (checado em compilação). Paginação com `LIMIT`/`OFFSET` no banco.
- Converte linhas do banco (`LinhaNota`) em entidades do domínio por uma função nomeada (`fn para_nota(linha: LinhaNota) -> Result<Nota, ErroRepositorio>`).
- Nomes de tabelas, colunas e valores gravados no banco seguem o [04-DATA-MODEL.md](./04-DATA-MODEL.md); a conversão para os tipos em português acontece aqui (ex.: `'proposed'` ↔ `StatusFase::Proposta`).
- Adapters de LLM normalizam erros de cada provedor para `ErroLlm` (RNF-14). Casos de uso nunca veem códigos HTTP de provedor.
- Nunca loga chave, prompt completo ou resposta completa (RNF-03, RNF-15).

### 4.4 `api`

- Handlers finos: extrair dados → montar a `Entrada` → chamar `caso_de_uso.executar` → converter para `Resposta`. **Sem regra de negócio.**
- Extratores próprios: `UsuarioAutenticado`, `Paginacao` (valida `page`/`pageSize`), `ChaveIdempotencia`.
- `erros.rs` converte `ErroAplicacao` em status HTTP + corpo padrão:

```json
{ "error": { "code": "phase_not_proposed", "message": "Aceite a fase anterior primeiro" } }
```

| `ErroAplicacao` | HTTP |
|---|---|
| `Validacao` | 400 |
| `NaoAutenticado` | 401 |
| `NaoEncontrado` (inclui recurso de outro usuário, RNF-09) | 404 |
| `Conflito` / idempotência em processamento | 409 |
| `ChaveIdempotenciaReutilizada` | 422 |
| `Dominio` (regra violada) | 422 |
| `Llm(...)` | 502 / 503 / 504 conforme RNF-14 |
| `Inesperado` | 500 (mensagem genérica, detalhe só no log) |

```rust
pub async fn criar_nota(
    State(estado): State<EstadoApp>,
    usuario: UsuarioAutenticado,
    Json(requisicao): Json<RequisicaoCriarNota>,
) -> Result<(StatusCode, Json<RespostaNota>), ErroApi> {
    let entrada = requisicao.para_entrada(usuario.id);
    let saida = estado.criar_nota.executar(entrada).await?;
    let resposta = RespostaNota::a_partir_de(saida);

    Ok((StatusCode::CREATED, Json(resposta)))
}
```

### 4.5 Composição (`inicializacao.rs`)

Único lugar que cria objetos concretos. Ler esse arquivo deve mostrar, de cima para baixo, como a aplicação é montada.

```rust
pub async fn montar_estado_app(configuracao: &Configuracao) -> Result<EstadoApp, ErroInicializacao> {
    let pool = banco::conectar(&configuracao.url_banco).await?;
    let relogio: Arc<dyn Relogio> = Arc::new(RelogioSistema);

    let repositorio_notas: Arc<dyn RepositorioNotas> = Arc::new(RepositorioNotasPostgres::new(pool.clone()));
    let repositorio_tarefas: Arc<dyn RepositorioTarefas> = Arc::new(RepositorioTarefasPostgres::new(pool.clone()));

    let criar_nota = CriarNota::new(repositorio_notas.clone(), repositorio_tarefas.clone(), relogio.clone());

    let estado = EstadoApp {
        criar_nota: Arc::new(criar_nota),
    };
    Ok(estado)
}
```

## 5. SOLID aplicado (sem exagero)

| Princípio | Como aparece aqui |
|---|---|
| **S** — responsabilidade única | Um caso de uso por arquivo; handler só traduz HTTP; repositório só persiste |
| **O** — aberto/fechado | Novo provedor de LLM = novo adapter implementando `ProvedorLlm`, sem mexer nos casos de uso (RNF-12) |
| **L** — substituição | Qualquer implementação de `RepositorioNotas` (Postgres ou fake de teste) funciona no caso de uso |
| **I** — interfaces enxutas | Traits pequenas por feature (`RepositorioNotas`, `RepositorioTarefas`), nada de um `Repositorio` gigante |
| **D** — inversão de dependência | Casos de uso dependem de `Arc<dyn Trait>`, nunca de `RepositorioXPostgres` |

Não criar abstração "para o futuro": só existe trait quando há pelo menos duas implementações reais ou um fake de teste que precisa dela.

## 6. Guia de legibilidade (obrigatório)

O código deve ser lido como um texto. Quando houver dúvida entre "curto e esperto" e "longo e óbvio", escolha **longo e óbvio**.

### 6.1 Regras

1. **Prefira `for`, `if`, `match` e `?`** a cadeias de iteradores com closures.
2. Closures (`|x| ...`) só quando forem **curtas (uma linha), sem closure dentro de closure** e com no máximo **um** adaptador encadeado. Se precisar de mais, use um `for` ou extraia uma função nomeada.
3. Para converter tipos, use **funções nomeadas** (`.map(SaidaNota::a_partir_de)`) ou `impl From`, nunca `map_err(|e| ...)` repetido em vários lugares.
4. Proibido `unwrap()`, `expect()`, `panic!`, `todo!` e `unimplemented!` fora de testes (garantido por lint, §6.4).
5. **Nomes em português e completos**, sem abreviação: `repositorio_roadmaps`, não `repo`; `fase`, não `f`. Detalhes em §6.2.
6. **Funções pequenas**: alvo de até ~30 linhas; o lint avisa acima de 40. Um nível de abstração por função.
7. **Sem lifetimes explícitos em APIs públicas** quando der para evitar. Prefira tipos donos (`String`, `Vec<T>`) e `&T` simples. Um `clone()` legível é melhor que um lifetime confuso.
8. **Genéricos só quando necessários.** Para injeção de dependência use `Arc<dyn Trait>`.
9. **Sem macros próprias** (`macro_rules!`). Só `derive`, `sqlx::query_as!` e as macros de teste.
10. **Sem números e strings mágicas**: constantes nomeadas (`const TAMANHO_MAXIMO_PAGINA: u32 = 100;`).
11. **Tipos explícitos** quando o tipo não é óbvio pela linha (`let fases: Vec<Fase> = ...`).
12. **Sem código comentado ou morto.** Comentários explicam o *porquê*; `///` em itens públicos citando o RF/RNF quando houver.
13. **Early return** em vez de `if` aninhado.
14. Um tipo público principal por arquivo; arquivos acima de ~300 linhas devem ser divididos.

### 6.2 Nomes em português

Todo nome criado no projeto é em português: módulos, arquivos, structs, enums e variantes, traits, funções, métodos, variáveis, constantes, campos e testes.

| Elemento | Convenção Rust | Exemplo |
|---|---|---|
| Tipos (struct, enum, trait) | `PascalCase` | `Fase`, `StatusFase`, `RepositorioNotas`, `ErroAplicacao` |
| Variantes de enum | `PascalCase` | `StatusFase::EmAndamento`, `ErroLlm::LimiteDeRequisicoes` |
| Funções, métodos, variáveis, módulos, arquivos | `snake_case` | `aceitar_fase`, `ids_tarefas`, `repositorio_notas_postgres.rs` |
| Constantes | `SCREAMING_SNAKE_CASE` | `TAMANHO_PADRAO_PAGINA` |
| Caso de uso | verbo no infinitivo + objeto | `GerarRoadmap`, `ValidarEvidencia` |
| Método que retorna `bool` | pergunta | `foi_aceita()`, `pertence_ao_usuario()`, `esta_vazia()` |
| Conversão | `a_partir_de` / `para_<tipo>` | `SaidaNota::a_partir_de(&nota)`, `requisicao.para_entrada(id)` |
| Teste | `ca_<id>_<comportamento>` | `ca_05_3_rejeita_vinculo_com_tarefa_de_outro_usuario` |

Regras:
- **Sem acentos nem `ç`** em identificadores (`configuracao`, não `configuração`). Textos exibidos ao usuário e comentários usam acentuação normal.
- **Continuam em inglês:** palavras da linguagem e da biblioteca padrão, nomes de crates e de itens de bibliotecas (`Result`, `Option`, `impl From`, `IntoResponse`, `State`, `Json`), o construtor idiomático `new`, os nomes dos crates de camada (`api`, `application`, `domain`, `infra`), siglas e termos técnicos consagrados (`id`, `llm`, `byok`, `dto`, `api`, `json`, `http`, `handler`, `pool`).
- **Termos do domínio** seguem o glossário do [01 §9](./01-VISION-AND-SCOPE.md#9-glossário): `roadmap`, `fase`, `tarefa`, `nota`, `skill`, `bloqueio`, `evidencia`, `entrevista`, `portfolio`.
- **Contratos externos ficam como estão especificados:** nomes de tabelas e colunas ([04](./04-DATA-MODEL.md)), campos do JSON da API e códigos de erro (RNF-14). Os structs de `requisicoes.rs`/`respostas.rs` usam `#[serde(rename = "...")]` ou `#[serde(rename_all = "camelCase")]` quando o nome do campo precisar diferir.

### 6.3 Exemplos

**Evitar** (cadeia de closures):

```rust
let titulos_aceitos: Vec<String> = roadmap
    .fases()
    .iter()
    .filter(|fase| fase.foi_aceita())
    .map(|fase| fase.titulo().to_string())
    .collect();
```

**Preferir:**

```rust
let mut titulos_aceitos: Vec<String> = Vec::new();
for fase in roadmap.fases() {
    if fase.foi_aceita() {
        titulos_aceitos.push(fase.titulo().to_string());
    }
}
```

**Evitar** (conversão de erro com closure em cada chamada):

```rust
let nota = repositorio.buscar(id).await.map_err(|e| ErroAplicacao::Inesperado(e.to_string()))?;
```

**Preferir** (`impl From` uma vez, `?` em todo lugar):

```rust
impl From<ErroRepositorio> for ErroAplicacao {
    fn from(erro: ErroRepositorio) -> Self {
        ErroAplicacao::Inesperado(erro.to_string())
    }
}

let nota = repositorio.buscar(id).await?;
```

**Evitar** (`Option` com combinadores):

```rust
let modelo = configuracao.modelo.clone().unwrap_or_else(|| provedor.modelo_padrao().to_string());
```

**Preferir:**

```rust
let modelo = match &configuracao.modelo {
    Some(modelo) => modelo.clone(),
    None => provedor.modelo_padrao().to_string(),
};
```

Permitido (curto, uma linha, sem aninhamento):

```rust
let tem_bloqueio_aberto = bloqueios.iter().any(|bloqueio| bloqueio.esta_aberto());
let saidas: Vec<SaidaNota> = notas.iter().map(SaidaNota::a_partir_de).collect();
```

### 6.4 Lints (fazem parte do QG-01/QG-02)

```toml
# backend/Cargo.toml
[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
unimplemented = "deny"
dbg_macro = "deny"
print_stdout = "deny"
too_many_lines = "warn"
too_many_arguments = "warn"
```

```toml
# backend/clippy.toml
too-many-lines-threshold = 40
too-many-arguments-threshold = 5
allow-unwrap-in-tests = true
allow-expect-in-tests = true
```

Cada crate herda com `[lints] workspace = true`. No CI: `cargo clippy --workspace --all-targets -- -D warnings`.

## 7. Erros

| Camada | Tipo | Exemplo |
|---|---|---|
| `domain` | Um enum por feature | `ErroRoadmap::FaseNaoEstaProposta`, `ErroNota::ConteudoVazio` |
| `application` | `ErroAplicacao` (único) + `ErroLlm` | `ErroAplicacao::Dominio(ErroDominio)`, `ErroAplicacao::Llm(ErroLlm::LimiteDeRequisicoes)` |
| `infra` | `ErroRepositorio`, erros dos adapters convertidos para portas | |
| `api` | `ErroApi` (envolve `ErroAplicacao` e implementa `IntoResponse`) | |

- Erro de regra de negócio é **valor de retorno** (`Result`), nunca pânico.
- Conversões entre camadas por `impl From`, para o `?` funcionar sem closures.
- As variantes de `ErroLlm` correspondem aos códigos do RNF-14, que continuam sendo os valores enviados na API e gravados no log (`invalid_key`, `rate_limited`, `quota_exceeded`, `timeout`, `provider_unavailable`, `invalid_output`, `schema_violation`, `context_too_large`).

## 8. Testes

| Tipo | Onde | Ferramenta | O que cobre |
|---|---|---|---|
| Unitário de domínio | `crates/domain/src/**` (`#[cfg(test)] mod testes`) | `cargo test` | Value objects, transições de status, regras (TDD obrigatório nos módulos críticos) |
| Unitário de caso de uso | `crates/application/src/**` | `cargo test` + `tokio::test` | Orquestração com **fakes escritos à mão** (`RepositorioNotasFake`, `ProvedorLlmFake`) |
| Integração de repositório | `crates/infra/tests/` | `#[sqlx::test]` (cria um banco temporário por teste no Postgres do Docker) | SQL, isolamento por usuário, constraints |
| Integração HTTP | `crates/api/tests/` | `#[sqlx::test]` + `tower::ServiceExt::oneshot` | Endpoints, status HTTP, acesso cruzado (RNF-09), paginação, idempotência |
| BDD | `crates/api/tests/features/*.feature` | `cucumber` (Gherkin com `# language: pt`) | Cenários do [02](./02-FUNCTIONAL-SPECS.md) |

- Fakes escritos à mão em vez de bibliotecas de mock: são mais fáceis de ler e depurar.
- Nome do teste cita o requisito: `fn ca_05_3_rejeita_vinculo_com_tarefa_de_outro_usuario()`.
- Provedor de LLM em teste é sempre fake (respostas fixas válidas, inválidas e erros 401/429/5xx). Chamada real só nos evals (QG-04).

## 9. Banco e migrations

- Migrations em `backend/migrations/` (`sqlx migrate add <nome>`), SQL puro, nunca editar migration já mesclada na `development`; criar outra.
- `cargo sqlx prepare --workspace` gera `.sqlx/` para o CI compilar sem banco (modo offline). O CI confere com `--check`.
- Restrições de integridade importantes também no banco (índices únicos parciais, `CHECK`), não só no código.
- Timestamps em `timestamptz` (UTC), ids `uuid` v4 gerados pela aplicação (`Uuid::new_v4()`, [ADR-0004](./adr/0004-banco-e-isolamento.md)).
