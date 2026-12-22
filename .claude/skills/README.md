# Skills de terceiros

Skills de agente copiadas de repositórios públicos, revisadas antes de entrar aqui: só texto (markdown), sem scripts, sem acesso à rede e sem instruções para mudar configurações do agente. Atualizar uma skill é uma cópia nova, revisada de novo, num PR `chore:`.

## Regra de precedência

As skills são guias gerais. **A spec do projeto prevalece** quando houver conflito:

| Conflito | O que vale |
|---|---|
| `no-slop-ui` desaconselha cantos grandes e botões em cápsula; `apple-design` traz tokens próprios (cores, fontes, vidro) | [11 — Identidade Visual](../../docs/11-VISUAL-IDENTITY.md): identidade Rampa, com cápsulas, cartões de 26 px e tokens próprios |
| `no-slop-ui` sugere shadcn/ui e Sonner | Untitled UI ([08](../../docs/08-FRONTEND-ARCHITECTURE.md)) |
| `rust-best-practices` prefere iteradores a laços manuais | `for`/`if`/`match` em vez de cadeias de closures ([07 §6](../../docs/07-BACKEND-ARCHITECTURE.md)) |
| `rust-best-practices` sugere `anyhow` em binários e nomes de teste em inglês | `thiserror` e código em português ([ADR-0002](../../docs/adr/0002-idioma-do-codigo.md)) |
| `rust-write-tests` e `rust-best-practices` sugerem crates de teste extras (`insta`, `pretty_assertions`) | Crate nova só com justificativa no PR |
| `taste-copywriting` dá exemplos de inglês e alemão | Textos de interface em pt-BR (doc 11 §3) |
| `supabase-postgres-best-practices` tem regras de RLS e notas do Supabase | Isolamento por usuário na aplicação (ADR-0004); ignore `security-rls-*` |
| `postgres-database-migration` sugere "fork" do banco (recurso da Timescale) | Testar a migration num banco de teste local |
| `animate` sugere a biblioteca Motion para molas e gestos | CSS ou `element.animate()`; dependência nova só com justificativa no PR |
| `animate` e `review-animations` citam skills do mesmo pacote que não trouxemos (`choreograph`, `pick-ui-library`, `improve-animations`) | Ignore a referência; componentes vêm do Untitled UI ([08](../../docs/08-FRONTEND-ARCHITECTURE.md)) |

## Origem

| Skill | Para quê | Origem (commit) | Licença |
|---|---|---|---|
| `no-slop-ui` | Revisar telas contra visual genérico de IA | [LeoStehlik/no-slop-ui](https://github.com/LeoStehlik/no-slop-ui) `2f72bec` | MIT |
| `taste-copywriting` | Textos de botões, erros e formulários | [Leonxlnx/taste-skill](https://github.com/Leonxlnx/taste-skill) `bada7b7`, `skills/taste-copywriting` | MIT |
| `apple-design` | Revisão no estilo das Human Interface Guidelines da Apple, textos em pt-BR | [dickwu/apple-design-skill](https://github.com/dickwu/apple-design-skill) `eb3fb3a`, `plugin/skills/apple-design` (sem as páginas da Apple) | MIT |
| `web-design-guidelines` | Revisão de interface e acessibilidade | [vercel-labs/agent-skills](https://github.com/vercel-labs/agent-skills) `18e8440` | MIT |
| `animate` | Criar animações: se vale animar, propriedade, curva e duração | [emilkowalski/skills](https://github.com/emilkowalski/skills) `82d613b`, `skills/animate` | MIT |
| `review-animations` | Revisar animações prontas; só roda quando chamada pelo nome | [emilkowalski/skills](https://github.com/emilkowalski/skills) `82d613b`, `skills/review-animations` | MIT |
| `tanstack-query` | Regras do TanStack Query v5 | [pproenca/dot-skills](https://github.com/pproenca/dot-skills) `cf93c57`, `skills/.curated/tanstack-query` | MIT |
| `rust-best-practices` | Rust idiomático, clippy e erros | [apollographql/skills](https://github.com/apollographql/skills) `7bb6475` | MIT |
| `rust-write-tests` | Testes em Rust guiados por invariantes | [pproenca/dot-skills](https://github.com/pproenca/dot-skills) `cf93c57`, `skills/.curated/rust-write-tests` | MIT |
| `security-review` | Revisão de segurança baseada no OWASP | [getsentry/skills](https://github.com/getsentry/skills) `c6bfe45` | CC BY-SA 4.0 (OWASP Cheat Sheet Series) |
| `supabase-postgres-best-practices` | Índices, consultas, locks e paginação no Postgres | [supabase/agent-skills](https://github.com/supabase/agent-skills) `c9be0e9` | MIT |
| `design-postgres-tables` | Modelagem de tabelas no Postgres | [timescale/pg-aiguide](https://github.com/timescale/pg-aiguide) `973ba41` | Apache-2.0 |
| `postgres-database-migration` | Migrations seguras, locks e rollback | [timescale/pg-aiguide](https://github.com/timescale/pg-aiguide) `973ba41` | Apache-2.0 |

Cada pasta traz o arquivo `LICENSE` da origem.

**Alterações feitas nas cópias:** removida a linha `allowed-tools` do `SKILL.md` de `rust-best-practices` e de `security-review`, para que as skills não liberem comandos sem confirmação. Nada mais foi alterado.

Do pacote `emilkowalski/skills` vieram só as duas skills de animação; o resto ficou de fora.

Avaliadas e não trazidas: a `design-taste-frontend` (taste-skill principal), que tem 111 MB de imagens, um hook que roda um script Node ao fim de cada resposta e foco em sites de marketing. A `claude-api` já vem com o Claude Code.
