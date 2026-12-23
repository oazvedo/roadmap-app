# 10 — Práticas de Desenvolvimento

> Valem para todo PR, feito por pessoa ou por agente de código. Adaptadas das práticas do projeto Barbearia para a stack deste projeto (Rust + React + Postgres).

## 1. Ambiente

- Tudo roda no WSL Ubuntu; `docker compose up -d` sobe banco, API e web sem passos manuais. Detalhes em [09](./09-ENVIRONMENT-AND-DOCKER.md).
- Segredos nunca no Git: `.env` ignorado, `.env.example` versionado.

## 2. Arquitetura

- **Backend:** monolito em Rust com camadas `api → application → domain`, e `infra` implementando as portas da `application`. Cada camada é um crate; dentro de cada crate, pastas por feature. Detalhes em [07](./07-BACKEND-ARCHITECTURE.md).
- **Frontend:** React + TypeScript (Vite), arquitetura baseada em features, componentes Untitled UI. Detalhes em [08](./08-FRONTEND-ARCHITECTURE.md).
- As features do backend e do frontend têm os mesmos nomes (`roadmaps`, `notas`, `skills`, `bloqueios`...), espelhando os RFs.
- Entrega por **fatia vertical**: um PR de feature leva a mudança de ponta a ponta (migration → domínio → caso de uso → endpoint → tela), dentro do limite de tamanho (§4).

## 3. Código (Clean Code + SOLID, legível acima de tudo)

- O público-alvo do código é um dev **júnior ou pleno em início**. Código esperto que exige explicação deve ser reescrito de forma óbvia.
- Guias obrigatórios: backend [07 §6](./07-BACKEND-ARCHITECTURE.md#6-guia-de-legibilidade-obrigatório), frontend [08 §5](./08-FRONTEND-ARCHITECTURE.md#5-guia-de-legibilidade-obrigatório). Em resumo:
  - `for`/`if`/`match` em vez de cadeias de closures; `function` em vez de arrow atribuída a `const` no React.
  - Funções pequenas, uma responsabilidade; nomes completos.
  - **Código em português** ([ADR-0002](./adr/0002-idioma-do-codigo.md)): tipos, funções, métodos, variáveis, arquivos, pastas e testes, sem acentos nem `ç`. Ficam em inglês só as palavras da linguagem, as APIs das bibliotecas, os nomes de camada (`api`, `application`, `domain`, `infra`) e os contratos externos (tabelas/colunas do banco, campos do JSON, códigos de erro). Detalhes em [07 §6.2](./07-BACKEND-ARCHITECTURE.md#62-nomes-em-português) e [08 §5.1](./08-FRONTEND-ARCHITECTURE.md#51-nomes-em-português).
  - Textos de interface em pt-BR, com acentuação.
  - Injeção de dependência por construtor, dependendo de abstrações (`Arc<dyn Trait>`).
  - Sem números ou strings mágicas; sem código comentado ou morto.
  - Erros de negócio como `Result` com enums de erro; nunca `unwrap`/`panic` fora de testes.
- `cargo fmt`, `cargo clippy -D warnings`, ESLint e Prettier sem avisos.

## 4. Git

- **Branches:**
  - `development` é a branch padrão e de integração: toda branch de tarefa sai dela e todo PR de tarefa volta para ela.
  - `main` é a versão estável: só recebe o PR de release `development → main` (merge commit), aberto ao fechar um marco do roadmap de execução ([06 §7](./06-METHODOLOGY-AND-WORKFLOW.md#7-roadmap-de-execução-do-mvp-sugestão)) ou quando o André decidir. A `development` nunca é apagada.
  - Correção urgente em produção: `hotfix/<nome>` a partir da `main`, PR para a `main` e depois o mesmo conteúdo para a `development`.
- **Nome da branch:** `feat/<tarefa>`, `fix/<tarefa>`, `refactor/<tarefa>`, `chore/<tarefa>`, `ci/<tarefa>` (pipeline e hooks), `docs/<tarefa>` (specs, ADRs, documentação), `hotfix/<nome>`.
- **Commits:** Conventional Commits (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`, `chore:`), citando o requisito quando houver: `feat(notas): vincular nota a tarefa (RF-05)`. O prefixo (`feat`, `fix`...) segue o padrão em inglês; a descrição é em português.
- **PR pequeno:** uma tarefa por PR.
- **Limite:** no máximo **500 linhas alteradas** por PR (adições + remoções, testes incluídos). Não contam arquivos gerados: `Cargo.lock`, `package-lock.json`, `.sqlx/` e componentes gerados pela CLI do Untitled UI (em PR próprio `chore:`). Passou disso, dividir em PRs encadeados.
- Nunca fazer push direto na `main` nem na `development`; todo código entra por PR, mesmo sem proteção técnica no GitHub.
- Merge na `development` só com CI verde, revisão de escopo (QG-03) e aprovação final do André.

## 5. Paginação (obrigatória)

- Todo endpoint que retorna lista é paginado. Nenhuma lista sem limite.
- Query: `page` (começa em 1, padrão 1) e `pageSize` (padrão 20, máximo 100; acima disso, `400`).
- Resposta:

```json
{ "items": [], "page": 1, "pageSize": 20, "totalItems": 135, "totalPages": 7 }
```

- Tipos compartilhados `RequisicaoPagina` e `ResultadoPaginado<T>` em `application/src/compartilhado/paginacao.rs`; o extrator `Paginacao` na `api` faz a validação. Os nomes dos parâmetros e campos JSON acima são o contrato da API e não mudam.
- Ordenação sempre explícita e estável (ex.: `note_date DESC, created_at DESC, id DESC`).
- Paginação no banco (`LIMIT`/`OFFSET` no SQL), nunca em memória.
- Paginação por cursor só com ADR aprovada.
- Frontend: componentes de lista sempre tratam paginação.

## 6. Idempotência (obrigatória)

Especialmente importante aqui: um `POST` repetido que chama LLM **gasta dinheiro da chave do usuário** (BYOK).

- Todo `POST` que cria algo ou gera efeito (gerar roadmap, regenerar fase, criar nota, validar evidência, iniciar entrevista, salvar chave) aceita o header `Idempotency-Key` (UUID). O frontend gera a chave uma vez por tentativa de envio e reaproveita em retries.
- O backend guarda, por usuário, chave + hash do corpo + resposta por 24 h (tabela `idempotency_keys`, ver [04 §2.16](./04-DATA-MODEL.md#216-idempotencykey-apoio-à-idempotência)):
  - mesma chave e mesmo corpo → devolve a resposta salva, sem executar de novo;
  - mesma chave e corpo diferente → `422`;
  - chave ainda em processamento → `409`;
  - a operação falhou → a chave é liberada, e repetir executa de novo. Só respostas de sucesso são salvas;
  - sem o cabeçalho, ou com um valor que não é UUID → `400`;
  - registro em processamento há mais tempo que o limite da operação → pode ser retomado.
- O dado criado e a conclusão da chave são gravados na mesma transação. A resposta salva pode ser só o `id` do que foi criado; a repetição lê o dado atual e responde com ele.
- Endpoints com streaming (SSE) registram a chave como "em processamento" e salvam o resultado final; repetição durante o processamento recebe `409`.
- Exceção: cadastro e login (`POST /auth/signup`, `POST /auth/login`) não usam `Idempotency-Key`, porque ainda não existe usuário para guardar a chave. O cadastro é protegido pela restrição `UNIQUE(email)` e o login não cria nada além da sessão ([ADR-0006](./adr/0006-autenticacao-e-sessao.md)).
- `PUT` e `DELETE` são idempotentes por definição (mesmo resultado se repetidos).
- Regras que evitam duplicidade também ficam como restrição no banco (ex.: um roadmap `active` por usuário, uma config BYOK ativa por usuário).
- Toda operação idempotente tem teste de integração que repete a chamada.
- A resposta salva **nunca** contém a chave BYOK (RNF-02).

## 7. Testes (obrigatórios em todo PR)

- Backend: unitários em `domain` e `application` (`cargo test`), com fakes escritos à mão.
- Integração: endpoints + banco com Postgres em container (`#[sqlx::test]`).
- BDD: cenários Gherkin do [02](./02-FUNCTIONAL-SPECS.md) com `cucumber`.
- Frontend: Vitest + Testing Library para componentes, hooks e páginas.
- Todo caso de uso novo ou alterado tem teste. Bug corrigido ganha teste que o reproduz.
- TDD obrigatório nos módulos críticos ([06 §2](./06-METHODOLOGY-AND-WORKFLOW.md#2-tdd-para-módulos-críticos)).
- `cargo test --workspace` e `npm test` passam antes de abrir o PR. Cobertura conforme [05](./05-QUALITY-GATES.md).

## 8. Commits e PRs sem atribuição a IA

- Não incluir `Co-Authored-By: Claude`, "Generated with Claude Code" ou qualquer atribuição a Claude/Anthropic (ou outra IA) em commits, descrições de PR ou comentários.
- Autor dos commits: a conta git configurada no WSL.

## 9. Template de PR

Todo PR usa `.github/pull_request_template.md`. PR sem template preenchido volta para ajuste.

```markdown
## Resumo
<!-- o que foi feito, em 1–3 frases -->

## Spec
- Requisitos: RF-__ / RNF-__
- Critérios de aceite: CA-__.__
- ADR: ADR-____ (se houver)

## Tipo
- [ ] feat  - [ ] fix  - [ ] refactor  - [ ] test  - [ ] docs  - [ ] chore

## O que mudou
-

## Como testar
1.

## Checklist
- [ ] Testes unitários e de integração passando (`cargo test`, `npm test`)
- [ ] Até 500 linhas alteradas (sem contar arquivos gerados)
- [ ] Listas paginadas
- [ ] POSTs de criação idempotentes, com teste de repetição
- [ ] Isolamento por usuário testado (RNF-09), quando acessa dados
- [ ] Sem segredos, chave BYOK fora de logs e respostas
- [ ] Código segue o guia de legibilidade (07 §6 / 08 §5), com nomes em português
- [ ] Sem atribuição a IA
- [ ] Conventional Commits
- [ ] Escopo igual ao da spec (checklist QG-03)
```

## 10. ADRs e specs

- **ADR** em `docs/adr/NNNN-titulo.md`. Seções: Status (Proposta, Aceita, Substituída por ADR-XXXX), Data, Contexto, Opções consideradas, Decisão, Consequências.
  - Toda decisão técnica relevante (tecnologia, padrão, estrutura, exceção a este guia) vira ADR. ADR aceita não é editada; é substituída por uma nova.
- **Spec**: os requisitos ficam em [02](./02-FUNCTIONAL-SPECS.md) e [03](./03-NON-FUNCTIONAL-AND-SECURITY.md). Antes do código de uma feature, o plano técnico vai em `docs/plans/RF-xx.md` com: Objetivo, Critérios de aceite cobertos, Contratos de API (rotas, request, response, erros), Mudanças no modelo de dados, Fora do escopo, Fases e PRs.
- Desenvolvimento guiado por spec: cada PR cita a spec e a fase do plano que atende; a revisão confere contra os critérios de aceite.
- Spec, plano e ADR entram em um PR `docs:` próprio, mesclado na `development` antes do primeiro PR de código da feature.

## 11. Fluxo

```text
Ideia → spec/plano (PR docs:) → implementação (branch feat/, PR para development)
      → CI verde (QG-01, QG-02, QG-04 se IA) → revisão de escopo (QG-03)
      → aprovação final do André → merge na development → status do RF atualizado
```

Release `development → main`: ao fechar um marco (M1…M7), abre-se o PR de release com CI verde; o merge depende da aprovação do André.
