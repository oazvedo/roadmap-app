# Instruções para agentes de código

## Antes de codar
- Leia `docs/00-INDEX.md` e `docs/10-PRACTICES.md`. Depois, o arquivo de spec da feature (`docs/02` a `docs/04`) e o plano em `docs/plans/`.
- A spec é a fonte da verdade. Se o código precisar divergir, atualize a spec PRIMEIRO, no mesmo PR ou num PR `docs:` anterior.
- Skills de terceiros em `.claude/skills/` são guias gerais: em conflito, a spec prevalece (ver `.claude/skills/README.md`).
- Não implemente nada listado como "Fora de escopo" em `docs/01-VISION-AND-SCOPE.md` §5 nem fora do escopo do plano.

## Código
- Backend: siga `docs/07-BACKEND-ARCHITECTURE.md` (camadas `api → application → domain`, `infra` implementa as portas).
- Frontend: siga `docs/08-FRONTEND-ARCHITECTURE.md` (arquitetura baseada em features, Untitled UI).
- **Código em português** (ADR-0002): tipos, funções, variáveis, arquivos e testes, sem acentos nem `ç`. Inglês só para palavras da linguagem, APIs de bibliotecas, nomes das camadas e contratos externos (banco, JSON, códigos de erro).
- **Legibilidade acima de tudo** (07 §6, 08 §5): `for`/`if`/`match` em vez de cadeias de closures; `function` em vez de arrow atribuída a `const`; funções pequenas; nomes completos; sem `unwrap`/`expect`/`panic` fora de testes.
- **Comentários: o mínimo possível**, no backend e no frontend. Não explicar o que o código já diz; só um porquê que ele não mostra.
- Módulos críticos (cripto BYOK, parser de LLM, regras de progresso/skills) com TDD.
- Toda lista paginada; todo POST de criação idempotente (`docs/10-PRACTICES.md` §5 e §6).
- Nunca logar nem retornar a chave BYOK.

## Git
- Branch a partir da `development`: `feat/`, `fix/`, `refactor/`, `chore/`, `docs/`, `ci/`. Nunca commitar direto na `main` ou na `development`.
- Conventional Commits, descrição em português, citando o RF quando houver.
- PR para a `development` usando `.github/pull_request_template.md`, no máximo 500 linhas (sem contar arquivos gerados).
- **Sem atribuição a IA**: nada de `Co-Authored-By: Claude`, "Generated with Claude Code" ou similar em commits, PRs ou comentários.
- Merge só com CI verde e aprovação do André.
