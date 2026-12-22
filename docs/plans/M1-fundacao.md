# Plano M1 — Fundação

- Status: Proposto
- Data: 2026-12-17
- Marco: M1 ([06 §7](../06-METHODOLOGY-AND-WORKFLOW.md#7-roadmap-de-execução-do-mvp-sugestão))
- ADRs: [ADR-0001](../adr/0001-stack.md), [ADR-0002](../adr/0002-idioma-do-codigo.md), [ADR-0008](../adr/0008-docker-compose-completo.md)

## Objetivo

Ter o esqueleto do projeto funcionando **de ponta a ponta, sem regra de negócio**: repositório, Postgres no Docker, backend Rust nas 4 camadas, frontend React com Untitled UI e CI com os quality gates. Ao final, qualquer feature (começando pelo RF-01) pode ser implementada só adicionando código, sem decidir estrutura.

O endpoint `GET /health` serve como **exemplo de referência** da arquitetura: passa por `api → application → infra` do mesmo jeito que as features vão passar.

## Fora do escopo

- Qualquer RF (cadastro, login, BYOK...). RF-01 é o próximo plano ([`RF-01.md`](./RF-01.md)), junto com [ADR-0004](../adr/0004-banco-e-isolamento.md) (banco e isolamento por usuário) e [ADR-0006](../adr/0006-autenticacao-e-sessao.md) (autenticação e sessão).
- Tabelas de domínio e migrations de negócio. A primeira migration nasce no RF-01.
- Deploy e hospedagem.

## Critérios de aceite

| ID | Critério |
|---|---|
| CA-M1.1 | Num clone limpo, `cp .env.example .env && docker compose up -d db` deixa o Postgres `healthy`, sem outros passos |
| CA-M1.2 | `cargo run -p api` sobe a API; `GET /health` retorna `200` com `{ "status": "ok", "database": "ok" }` |
| CA-M1.3 | Com o Postgres parado, `GET /health` retorna `503` com `{ "status": "degraded", "database": "unavailable" }`, sem pânico |
| CA-M1.4 | Toda resposta tem o cabeçalho `x-request-id`, e os logs saem em JSON com o mesmo `request_id` (RNF-18) |
| CA-M1.5 | `npm run dev` abre a página inicial, que mostra o status da API usando componentes do Untitled UI, com estados de carregando e erro |
| CA-M1.6 | Um `unwrap()` fora de teste faz o `cargo clippy` falhar; um import de arquivo interno de outra feature faz o ESLint falhar |
| CA-M1.7 | O CI roda QG-01 e QG-02 em todo PR para `development` e fica verde |
| CA-M1.8 | Testes: unitário do caso de uso `VerificarSaude` com fake, integração HTTP do `/health` com `#[sqlx::test]`, teste da página inicial com MSW |
| CA-M1.9 | `docker compose up -d` inicia banco, API e web juntos, sem outros passos; os três ficam `healthy` |

## PRs

Cada PR com no máximo 500 linhas alteradas, sem contar arquivos gerados ([10 §4](../10-PRACTICES.md#4-git)).

### PR 0 — Commit inicial (exceção à regra de PR)

Não existe `development` antes do primeiro commit, então este é o **único** commit feito direto na `main`.

- `git init -b main`
- `.gitignore` (Rust, Node, `.env*` exceto `.env.example`, `target/`, `node_modules/`, `dist/`)
- `docs/` (specs, ADRs e este plano)
- Criar `development` a partir da `main`, criar o repositório no GitHub (privado), enviar as duas branches e definir `development` como branch padrão

### PR 1 — `chore/ambiente-local`

| Arquivo | Conteúdo |
|---|---|
| `docker-compose.yml` | Serviço `db` (Postgres 17, healthcheck, volume), conforme [09 §3](../09-ENVIRONMENT-AND-DOCKER.md#3-serviços-no-docker) |
| `.env.example` | Variáveis de [09 §4](../09-ENVIRONMENT-AND-DOCKER.md#4-variáveis-de-ambiente) com valores falsos |
| `README.md` | O que é o projeto, pré-requisitos e como rodar em 5 comandos; aponta para `docs/00-INDEX.md` |
| `CLAUDE.md` | Regras para agentes: ler `docs/00-INDEX.md` e `docs/10-PRACTICES.md` antes de codar; spec é a fonte da verdade; código em português; guia de legibilidade; sem atribuição a IA |
| `.github/pull_request_template.md` | Template de [10 §9](../10-PRACTICES.md#9-template-de-pr) |

Atende: CA-M1.1.

### PR 2 — `chore/backend-esqueleto`

| Arquivo | Conteúdo |
|---|---|
| `backend/Cargo.toml` | Workspace com os 4 crates, `[workspace.dependencies]` e `[workspace.lints]` ([07 §6.4](../07-BACKEND-ARCHITECTURE.md#64-lints-fazem-parte-do-qg-01qg-02)) |
| `backend/rust-toolchain.toml`, `backend/clippy.toml`, `backend/rustfmt.toml` | Toolchain fixa e configuração de lint/format |
| `crates/domain` | Só `lib.rs` (a estrutura de pastas nasce com o RF-01) |
| `crates/application` | `saude/portas.rs` (trait `VerificadorBanco`), `saude/casos_de_uso/verificar_saude.rs` (`VerificarSaude` + `SaidaSaude`) e teste unitário com `VerificadorBancoFake` |
| `crates/infra` | `configuracao.rs` (lê variáveis de ambiente), `banco.rs` (pool com conexão sob demanda e timeout de 2 s), `saude.rs` (`VerificadorBancoPostgres`, `SELECT 1`) |
| `crates/api` | `main.rs` (carrega `.env`, logs JSON), `inicializacao.rs`, `estado_app.rs`, `rotas.rs` (`x-request-id` e log por requisição via `tower-http`, CORS para `CORS_ALLOWED_ORIGIN`), `endpoints/saude/handlers.rs` e `respostas.rs` |
| `crates/api/tests/saude.rs` | Integração: `/health` com banco (200), sem banco (503) e `x-request-id` presente |

`ErroAplicacao` e `ErroApi` (corpo de erro padrão) ficam para o RF-01, o primeiro caso de uso que retorna erro. Criar antes seria código sem uso.

Se passar de 500 linhas, dividir em **2a** (workspace, lints e crates `domain`/`application`) e **2b** (`infra` e `api`).

Atende: CA-M1.2, CA-M1.3, CA-M1.4, CA-M1.6 (parte backend), CA-M1.8 (parte backend).

### PR 2c — `chore/docker-completo`

| Arquivo | Conteúdo |
|---|---|
| `backend/Dockerfile`, `backend/.dockerignore` | Imagem da API em dois estágios |
| `docker-compose.yml` | Serviço `api`, iniciado depois do `db` ([ADR-0008](../adr/0008-docker-compose-completo.md)) |

Atende: CA-M1.9 (banco e API).

### PR 3 — `chore/untitled-ui`

Resultado de `npx untitledui@latest init frontend --vite --yes` (Vite, React, TypeScript, Tailwind e tema), reduzido aos componentes base (button, badge, input, loading indicator, empty state) e ao que eles importam. Nenhum componente é editado à mão: só são removidos componentes, dependências e arquivos de repositório do starter kit que o projeto não usa. A página inicial do starter fica até o PR 4 substituí-la. Arquivos gerados não contam no limite.

### PR 4 — `chore/frontend-esqueleto`

| Arquivo | Conteúdo |
|---|---|
| `tsconfig.json` | `strict: true` |
| `eslint.config.js`, `.prettierrc` | Regras de [08 §5](../08-FRONTEND-ARCHITECTURE.md#5-guia-de-legibilidade-obrigatório) e fronteiras entre features ([08 §3](../08-FRONTEND-ARCHITECTURE.md#3-regras-de-dependência)) |
| `src/app/` | `main.tsx`, `App.tsx`, `rotas.tsx`, `provedores.tsx` (tema e TanStack Query), `layouts/LayoutApp.tsx`, `PaginaNaoEncontrada.tsx` |
| `src/compartilhado/api/` | `cliente-http.ts` (`get` com URL base de `VITE_API_BASE_URL`) e `erro-api.ts` |
| `src/compartilhado/componentes/` | `EstadoCarregando`, `EstadoErro` |
| `src/features/saude/` | `api/saude-api.ts`, `hooks/use-saude.ts`, `paginas/PaginaInicial.tsx`, `index.ts` |
| `frontend/Dockerfile`, `docker-compose.yml` | Serviço `web`: servidor do Vite com o código montado como volume ([ADR-0008](../adr/0008-docker-compose-completo.md)) |
| Testes | Vitest + Testing Library + MSW: `PaginaInicial.test.tsx` (ok, erro, carregando) |

Dividido por causa do limite de 500 linhas: **4a** `chore/frontend-ferramentas` (ESLint, Prettier, Vitest, MSW e `compartilhado/api`) e **4b** `chore/frontend-esqueleto` (`app`, componentes de estado, `features/saude` e Docker).

`post`, envio de credenciais, `idempotencia.ts` e `paginacao.ts` ficam para a primeira feature que usar cada um (RF-01 em diante). Criar antes seria código sem uso.

Atende: CA-M1.5, CA-M1.6 (parte frontend), CA-M1.8 (parte frontend), CA-M1.9 (web).

### PR 5 — `ci/quality-gates`

| Arquivo | Conteúdo |
|---|---|
| `.github/workflows/ci.yml` | Jobs `backend`, `frontend` e `segredos` de [05 QG-02](../05-QUALITY-GATES.md#qg-02--ci--pull-request) |
| `lefthook.yml` | Hooks de pre-commit de [05 QG-01](../05-QUALITY-GATES.md#qg-01--local--pre-commit) |
| `backend/deny.toml` | Configuração do `cargo deny` (advisories) |
| `.gitleaks.toml` | Configuração do gitleaks, com regras extras para padrões de chave de LLM (`sk-`, `sk-ant-`, `xai-`) |

Atende: CA-M1.7.

Depois do merge: PR de release `development → main` fechando o M1.

## Dependências entre PRs

```text
PR 0 ──► PR 1 ──► PR 2 ──────────────► PR 5
              └─► PR 3 ──► PR 4 ──────┘
```

PR 2 e PR 3/4 podem andar em paralelo depois do PR 1. O PR 5 entra por último, quando há código para o CI verificar.

## Riscos

| Risco | Mitigação |
|---|---|
| Comando da CLI do Untitled UI diferente do documentado | Conferir na doc oficial antes do PR 3 e corrigir o [08](../08-FRONTEND-ARCHITECTURE.md) se mudar |
| Tempo de compilação do Rust deixar o CI lento | `Swatinem/rust-cache` desde o PR 5 |
| `#[sqlx::test]` sem permissão de criar banco | Usuário padrão do container já tem; documentado em [09 §6](../09-ENVIRONMENT-AND-DOCKER.md#6-testes-de-integração-com-banco) |
