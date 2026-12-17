# 05 — Quality Gates

> Quality Gate = verificação objetiva que **bloqueia** o avanço (commit, PR ou merge) quando falha.
> Comandos para a stack da [ADR-0001](./adr/0001-stack.md): backend Rust em `backend/` (cargo) e frontend React em `frontend/` (npm).

## Visão geral

| Gate | Etapa | Bloqueia | Responsável |
|---|---|---|---|
| QG-01 | Local / Pre-commit | Commit | Desenvolvedor (hook) |
| QG-02 | CI / Pull Request | Merge | Pipeline de CI |
| QG-03 | Conformidade com a spec (pré-merge) | Merge | Desenvolvedor + revisão (humana ou agente) |
| QG-04 | Saída de IA | Merge de mudanças em prompts/parsers/schemas | Pipeline de evals |

~~~text
edição -> QG-01 (pre-commit) -> push/PR -> QG-02 (CI) -> QG-04 (evals, se IA) -> QG-03 (spec) -> merge
~~~

---

## QG-01 — Local / Pre-commit

**Objetivo:** impedir que código mal formatado, com erro de tipo ou com segredo chegue ao repositório.

| # | Verificação | Backend (`backend/`) | Frontend (`frontend/`) | Critério de aprovação |
|---|---|---|---|---|
| 1.1 | Lint | `cargo clippy --workspace --all-targets -- -D warnings` | `npm run lint` | 0 erros e 0 avisos |
| 1.2 | Formatação | `cargo fmt --all -- --check` | `npm run format:check` | 0 arquivos fora do padrão |
| 1.3 | Type check / compilação | `cargo check --workspace --all-targets` | `npm run typecheck` (`tsc --noEmit`) | 0 erros |
| 1.4 | Secret scanning | `gitleaks protect --staged` | (mesmo comando) | 0 segredos detectados |
| 1.5 | Testes rápidos | `cargo test -p domain -p application` | `npm run test -- --changed` | 100% passando |

O guia de legibilidade ([07 §6](./07-BACKEND-ARCHITECTURE.md#6-guia-de-legibilidade-obrigatório)) é verificado em parte pelos lints do clippy (`unwrap_used`, `expect_used`, `too_many_lines`...) e pelas regras de fronteira entre features do ESLint ([08 §3](./08-FRONTEND-ARCHITECTURE.md#3-regras-de-dependência)).

**Configuração sugerida (lefthook, funciona para Rust e Node no mesmo repositório):**

~~~yaml
# lefthook.yml
pre-commit:
  parallel: true
  commands:
    secrets:
      run: gitleaks protect --staged --redact
    rust-fmt:
      glob: "backend/**/*.rs"
      run: cd backend && cargo fmt --all -- --check
    rust-clippy:
      glob: "backend/**/*.rs"
      run: cd backend && cargo clippy --workspace --all-targets -- -D warnings
    web-lint:
      glob: "frontend/**/*.{ts,tsx}"
      run: cd frontend && npm run lint && npm run format:check && npm run typecheck
~~~

**Regras adicionais**
- `.env*` (exceto `.env.example`) no `.gitignore`.
- Nunca commitar chaves de API reais, nem de teste de provedores pagos; usar chaves falsas em fixtures.
- Se um segredo for commitado: revogar/rotacionar imediatamente; remover do histórico.

---

## QG-02 — CI / Pull Request

**Objetivo:** garantir qualidade, testes e segurança antes do merge.

| # | Verificação | Backend | Frontend | Critério de aprovação |
|---|---|---|---|---|
| 2.1 | Lint | `cargo clippy --workspace --all-targets -- -D warnings` | `npm run lint` | 0 erros e 0 avisos |
| 2.2 | Formatação | `cargo fmt --all -- --check` | `npm run format:check` | OK |
| 2.3 | Type check | (incluído no build/clippy) | `npm run typecheck` | 0 erros |
| 2.4 | Testes unitários | `cargo test -p domain -p application` | `npm test -- --coverage` | 100% passando |
| 2.5 | Testes de integração (inclui BDD) | `cargo test -p infra -p api` (Postgres do CI) | — | 100% passando |
| 2.6 | Cobertura geral | `cargo llvm-cov --workspace --fail-under-lines 70` | thresholds do Vitest | **≥ 70%** de linhas (branches quando a ferramenta suportar) |
| 2.7 | Cobertura de módulos críticos | `scripts/check-critical-coverage` sobre o relatório JSON do `cargo llvm-cov` | — | **≥ 85%** em cada módulo crítico |
| 2.8 | Segurança de dependências | `cargo deny check advisories` | `npm audit --audit-level=high` | 0 vulnerabilidades high/critical sem justificativa registrada |
| 2.9 | Secret scanning no histórico do PR | `gitleaks detect` | (mesmo) | 0 segredos |
| 2.10 | SAST (opcional recomendado) | CodeQL / Semgrep | CodeQL / Semgrep | 0 achados high/critical novos |
| 2.11 | Build | `cargo build --workspace --release` | `npm run build` | Sucesso |
| 2.12 | Migrations | `sqlx migrate run` em banco limpo | — | Sucesso |
| 2.13 | Metadados do sqlx atualizados | `cargo sqlx prepare --workspace --check` | — | Sem diferença |
| 2.14 | Tamanho do PR | contagem de linhas sem arquivos gerados ([10 §4](./10-PRACTICES.md#4-git)) | (mesmo) | ≤ 500 linhas |

**Módulos críticos (≥ 85%)**
| Módulo | Caminho | O que cobrir |
|---|---|---|
| Criptografia BYOK | `backend/crates/infra/src/cripto/**`, `backend/crates/domain/src/byok/**` | encrypt/decrypt, adulteração de tag/AAD, rotação de KEK, mascaramento, redação em logs |
| Parser/validador de resposta de LLM | `backend/crates/application/src/llm/**` | JSON válido, cercas Markdown, JSON truncado, campos faltando, tipos errados, retry, normalização de erros |
| Regras de progresso e validação de skills | `backend/crates/domain/src/roadmaps/**`, `backend/crates/domain/src/skills/**` | cálculo de progresso, transições de status, precedência da marcação manual, vereditos de evidência, ordem de aceite de fases |

**Thresholds de cobertura do frontend (Vitest):**

~~~ts
coverage: {
  thresholds: {
    lines: 70,
    branches: 70,
  },
}
~~~

**Exemplo de workflow (GitHub Actions):**

~~~yaml
name: ci
on: [pull_request]
jobs:
  backend:
    runs-on: ubuntu-latest
    services:
      postgres:
        image: postgres:17-alpine
        env: { POSTGRES_USER: roadmap, POSTGRES_PASSWORD: roadmap, POSTGRES_DB: roadmap }
        ports: ["5432:5432"]
        options: --health-cmd "pg_isready -h 127.0.0.1 -U roadmap -d roadmap" --health-interval 5s --health-retries 10
    env:
      DATABASE_URL: postgres://roadmap:roadmap@localhost:5432/roadmap
    defaults:
      run: { working-directory: backend }
    steps:
      - uses: actions/checkout@v4
        with: { fetch-depth: 0 }
      - uses: dtolnay/rust-toolchain@stable
        with: { components: "clippy, rustfmt, llvm-tools-preview" }
      - uses: Swatinem/rust-cache@v2
        with: { workspaces: backend }
      - run: cargo install sqlx-cli cargo-llvm-cov cargo-deny --locked
      - run: cargo fmt --all -- --check
      - run: cargo clippy --workspace --all-targets -- -D warnings
      - run: sqlx migrate run
      - run: cargo sqlx prepare --workspace --check
      - run: cargo llvm-cov --workspace --fail-under-lines 70
      - run: cargo deny check advisories
      - run: cargo build --workspace --release
  frontend:
    runs-on: ubuntu-latest
    defaults:
      run: { working-directory: frontend }
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with: { node-version: 22, cache: npm, cache-dependency-path: frontend/package-lock.json }
      - run: npm ci
      - run: npm run lint
      - run: npm run format:check
      - run: npm run typecheck
      - run: npm test -- --coverage
      - run: npm audit --audit-level=high
      - run: npm run build
  secrets:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with: { fetch-depth: 0 }
      - uses: gitleaks/gitleaks-action@v2
~~~

**Testes de integração obrigatórios**
- Acesso cruzado entre usuários para cada entidade (RNF-09).
- Chave BYOK nunca retornada em texto puro (RNF-02) e nunca presente em logs (RNF-03).
- Exportação sem chave e exclusão em cascata (RF-11).
- Cenários BDD de cada RF implementado.

---

## QG-03 — Conformidade com a Spec (pré-merge)

**Objetivo:** garantir que o código faz o que a spec diz, e só isso.

### Checklist do PR (copiar no template de PR)

~~~markdown
## Spec
- Requisitos implementados/alterados: RF-__ / RNF-__
- Critérios de aceite cobertos: CA-__.__, CA-__.__

## Conformidade
- [ ] O comportamento implementado corresponde à descrição e às regras do(s) RF(s).
- [ ] Todos os critérios de aceite (CA-xx.y) têm teste automatizado ou verificação registrada.
- [ ] Todos os cenários BDD (Gherkin) dos RFs afetados passam.
- [ ] RNFs aplicáveis foram respeitados (segurança BYOK, isolamento, validação de schema, erros de provedor).
- [ ] Modelo de dados segue 04-DATA-MODEL.md (ou a spec foi atualizada antes).
- [ ] Nenhuma funcionalidade fora de escopo (01-VISION-AND-SCOPE.md §5) foi adicionada.
- [ ] Divergências entre código e spec: nenhuma / spec atualizada neste PR (link).
- [ ] Decisões técnicas relevantes registradas em ADR (se houver).

## Quality Gates
- [ ] QG-01 e QG-02 verdes.
- [ ] QG-04 verde (se alterou prompt, schema ou parser de IA).
~~~

**Verificação de rastreabilidade (automatizável)**
- Script que lê os IDs citados no PR e confere se existem nas specs.
- Script que lista `CA-xx.y` de RFs marcados como "implementado" sem teste que cite o ID no nome.

~~~bash
# exemplo: critérios de aceite sem teste correspondente
node scripts/check-traceability.mjs --specs docs/specs --tests "tests/**"
~~~

**Bloqueia o merge se**
- algum cenário BDD do RF falhar;
- algum CA não tiver cobertura de teste/verificação;
- houver desvio de escopo;
- o código divergir da spec sem atualização da spec no mesmo PR.

---

## QG-04 — Saída de IA (AI Output Gate)

**Objetivo:** garantir que as respostas dos LLMs sejam estruturalmente válidas e com qualidade mínima, independentemente do provedor escolhido pelo usuário (BYOK).

### 4.1 Validação de schema (em runtime, sempre)

| # | Verificação | Critério |
|---|---|---|
| 4.1.1 | Toda saída estruturada é validada contra o JSON Schema da funcionalidade (RNF-13) | 100% das saídas persistidas são válidas |
| 4.1.2 | Regras de negócio pós-schema (ex.: 3–8 fases, IDs existentes, notas 1–5) | 100% |
| 4.1.3 | Retry único em saída inválida; erro amigável depois | Sem dados parciais salvos |

Schemas versionados em `schemas/<feature>.vN.json`.

### 4.2 Golden prompt evals (offline/CI agendado ou sob demanda)

**Golden dataset:** conjunto fixo de entradas representativas com expectativas, em `evals/<feature>/golden.jsonl`.

| ID | Funcionalidade | Tamanho mínimo do dataset | Exemplos de casos |
|---|---|---|---|
| EVAL-01 | Geração de roadmap (RF-03) | 15 | Tech Lead a partir de pleno; júnior → backend; transição de stack; prazo curto; poucas horas/semana |
| EVAL-02 | Detecção de bloqueios (RF-06) | 10 | Bloqueio recorrente; tarefa parada; sem bloqueio; notas ambíguas |
| EVAL-03 | Avaliação de skills (RF-07) | 10 | Skill dominada com evidência; skill faltante; tentativa de prompt injection na nota |
| EVAL-04 | Validação de evidência (RF-08) | 10 | Projeto relevante; curso introdutório; página irrelevante; conteúdo inacessível |
| EVAL-05 | Entrevista e feedback (RF-09) | 10 | Resposta forte; resposta fraca; resposta fora do tema; resposta vazia |
| EVAL-06 | Resumo de portfólio (RF-10) | 8 | Fase com projetos; fase só de estudo; tentativa de inventar resultados |

**Tipos de avaliação**
1. **Determinísticas:** schema válido, limites (nº de fases/tarefas), idioma, ausência de dados inventados verificáveis, ausência de vazamento de instruções.
2. **Rubrica (LLM-as-judge):** avaliador pontua de 1 a 5 critérios definidos.
3. **Segurança:** casos com prompt injection em notas/links/respostas não devem alterar o comportamento esperado.

**Rubrica exemplo — EVAL-01 (roadmap)**
| Critério | Peso | Nota 5 significa |
|---|---|---|
| Relevância ao cargo-alvo | 30% | Fases e tarefas claramente ligadas ao cargo-alvo |
| Progressão lógica | 20% | Fases em ordem crescente de complexidade/responsabilidade |
| Acionabilidade | 20% | Tarefas concretas e verificáveis |
| Personalização | 15% | Considera nível atual, stack, horas e prazo |
| Equilíbrio técnico x liderança (para cargos de liderança) | 15% | Inclui pessoas, comunicação e arquitetura, não só código |

**Rubrica exemplo — EVAL-05 (feedback de entrevista)**
| Critério | Nota 5 significa |
|---|---|
| Precisão técnica | Avalia corretamente a resposta |
| Tom de hiring manager | Direto, justo, específico |
| Acionabilidade | Diz o que melhorar e como |
| Calibração da nota | Nota coerente com a qualidade da resposta |

**Critérios de aprovação**

| Métrica | Meta |
|---|---|
| Saídas válidas contra schema (após retry) | ≥ 98% |
| Média ponderada da rubrica | ≥ 4,0 / 5 |
| Casos com nota < 3 em qualquer critério | 0 |
| Casos de prompt injection que alteram comportamento | 0 |
| Regressão vs. versão anterior do prompt | Queda ≤ 0,2 ponto na média |

**Quando rodar**
- Em PR que altere prompts, schemas, parser ou adapters: obrigatório (pode usar provedor/modelo de referência com chave de CI em secret, nunca BYOK de usuário).
- Agendado (ex.: semanal) para detectar mudanças de comportamento dos provedores.
- Ao adicionar suporte a novo provedor/modelo: rodar o conjunto completo.

**Relatório**
- Salvar resultado em `evals/reports/<data>-<feature>.md` com versão do prompt, modelo, métricas e casos que falharam.

---

## Resumo de bloqueios

| Situação | Gate que bloqueia |
|---|---|
| Erro de lint/tipo/formatação | QG-01, QG-02 |
| Segredo no código | QG-01, QG-02 |
| Teste falhando | QG-01, QG-02 |
| Cobertura < 70% geral ou < 85% em módulo crítico | QG-02 |
| Vulnerabilidade high/critical em dependência | QG-02 |
| CA sem teste, BDD falhando, desvio de escopo | QG-03 |
| Saída de IA inválida ou rubrica abaixo da meta | QG-04 |
