# Skills de terceiros

Skills de agente copiadas de repositórios públicos, revisadas antes de entrar aqui: sem acesso à rede ao serem carregadas e sem instruções para mudar configurações do agente. A regra é só texto (markdown); as exceções, com scripts locais lidos antes de entrar, são `ui-ux-pro-max`, `ui-ux-master` e `scrolltide-ai-studio`, instaladas a pedido do André. Atualizar uma skill é uma cópia nova, revisada de novo, num PR `chore:`.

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
| `ui-ux-pro-max` sugere estilos, paletas e fontes por tipo de produto; `ui-ux-master` pede uma fonte e um fundo diferentes por rascunho; `scrolltide-ai-studio` traz cores e fontes próprias | Tokens, fontes e componentes do [11 — Identidade Visual](../../docs/11-VISUAL-IDENTITY.md) |
| `ui-ux-master` pede três rascunhos e ajudantes que julgam a tela | Vale para telas novas e redesenhos; agentes extras só se o André pedir |
| `scrolltide-ai-studio` é feita para sites que contam uma história com a rolagem, e sugere Lenis | Usar na página pública. No app, só ideias pontuais, como a linha que se desenha; dependência nova só com justificativa no PR |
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
| `ui-ux-pro-max` | Regras de UX, com busca por assunto (celular, toque, formulários, gráficos) | [nextlevelbuilder/ui-ux-pro-max-skill](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) `c5bf3c9`, `.claude/skills/ui-ux-pro-max` | MIT |
| `ui-ux-master` | Processo de desenho: três primeiras telas, escolher, usar e conferir | [vibecodooor/ui-ux-master](https://github.com/vibecodooor/ui-ux-master) `a626d85`, `ui-ux-master` | MIT |
| `scrolltide-ai-studio` | Páginas guiadas pela rolagem | [scrolltide/ai-studio-skill](https://github.com/scrolltide/ai-studio-skill) `c8c10b2`, `skills/scrolltide-ai-studio` | MIT (sem a `library/`, que tem licença própria) |
| `tanstack-query` | Regras do TanStack Query v5 | [pproenca/dot-skills](https://github.com/pproenca/dot-skills) `cf93c57`, `skills/.curated/tanstack-query` | MIT |
| `rust-best-practices` | Rust idiomático, clippy e erros | [apollographql/skills](https://github.com/apollographql/skills) `7bb6475` | MIT |
| `rust-write-tests` | Testes em Rust guiados por invariantes | [pproenca/dot-skills](https://github.com/pproenca/dot-skills) `cf93c57`, `skills/.curated/rust-write-tests` | MIT |
| `security-review` | Revisão de segurança baseada no OWASP | [getsentry/skills](https://github.com/getsentry/skills) `c6bfe45` | CC BY-SA 4.0 (OWASP Cheat Sheet Series) |
| `supabase-postgres-best-practices` | Índices, consultas, locks e paginação no Postgres | [supabase/agent-skills](https://github.com/supabase/agent-skills) `c9be0e9` | MIT |
| `design-postgres-tables` | Modelagem de tabelas no Postgres | [timescale/pg-aiguide](https://github.com/timescale/pg-aiguide) `973ba41` | Apache-2.0 |
| `postgres-database-migration` | Migrations seguras, locks e rollback | [timescale/pg-aiguide](https://github.com/timescale/pg-aiguide) `973ba41` | Apache-2.0 |

Cada pasta traz o arquivo `LICENSE` da origem.

**Alterações feitas nas cópias:** removida a linha `allowed-tools` do `SKILL.md` de `rust-best-practices` e de `security-review`, para que as skills não liberem comandos sem confirmação. Nas três skills de UI com scripts:

- `ui-ux-pro-max`: sem os testes, o validador de dados e dois arquivos que só ele usa.
- `ui-ux-master`: sem as fontes, `face.py` e `studio.py` (este precisa do Blender). `look.py`, `audit.py` e `fold.py` pedem Python com Playwright e Pillow.
- `scrolltide-ai-studio`: sem a pasta `library/`, cuja licença proíbe redistribuir, e sem a seção que mandava o agente divulgar os planos pagos do Scrolltide.

Nada mais foi alterado.

Do pacote `emilkowalski/skills` vieram só as duas skills de animação; o resto ficou de fora.

Avaliadas e não trazidas: a `design-taste-frontend` (taste-skill principal), que tem 111 MB de imagens, um hook que roda um script Node ao fim de cada resposta e foco em sites de marketing. A `claude-api` já vem com o Claude Code.
