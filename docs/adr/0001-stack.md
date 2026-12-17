# ADR-0001 — Stack do app e arquitetura de código

- Status: Aceita
- Data: 2026-12-17
- Requisitos relacionados: RNF-01, RNF-09, RNF-12, RNF-13, RNF-17, RNF-20

## Contexto

O MVP precisa de um backend seguro para BYOK (criptografia, isolamento por usuário, parser de LLM), uma interface web responsiva e acessível em pt-BR e um banco relacional. O código deve ser legível para devs júnior/pleno e manter regras de negócio separadas de framework.

## Opções consideradas

| Área | Opções |
|---|---|
| Backend | Rust (axum), .NET, Node/TypeScript |
| Arquitetura do backend | Camadas (api, application, domain, infra), Vertical Slice puro, MVC simples |
| Frontend | React + Vite, Next.js |
| Componentes | Untitled UI React, shadcn/ui, MUI |
| Arquitetura do frontend | Feature-based, por tipo de arquivo (components/, hooks/, pages/) |
| Banco | PostgreSQL, SQLite |

## Decisão

- **Backend em Rust** com `axum`, `tokio` e `sqlx`, em **arquitetura em camadas**: `api`, `application`, `domain`, `infra`, um crate por camada, com dependências apontando para dentro e `infra` implementando portas da `application`. Detalhes em [07](../07-BACKEND-ARCHITECTURE.md).
- **Código legível como requisito**: guia de legibilidade obrigatório (sem cadeias de closures, sem `unwrap`, funções pequenas, nomes completos), garantido por lints.
- **Frontend em React + TypeScript + Vite**, com **Untitled UI React** (Tailwind + React Aria) e **arquitetura baseada em features**. Detalhes em [08](../08-FRONTEND-ARCHITECTURE.md).
- **PostgreSQL 17 em Docker** (`docker compose`), migrations com `sqlx`. Detalhes em [09](../09-ENVIRONMENT-AND-DOCKER.md).

## Consequências

**Positivas**
- O compilador impede dependências proibidas entre camadas (cada camada é um crate).
- Rust e `sqlx` pegam erros de tipo e de SQL em compilação.
- Untitled UI entrega componentes acessíveis, ajudando no RNF-17; o código dos componentes fica no repositório e pode ser ajustado.
- Features com o mesmo nome no backend e no frontend facilitam achar o código de um RF.

**Negativas / riscos**
- Rust tem curva de aprendizado maior; mitigado pelo guia de legibilidade e pelos lints.
- Camadas separadas geram mais arquivos e conversões (request → input → entidade → output → response). Aceito em troca de clareza.
- Tempo de compilação maior; mitigado com cache no CI (`Swatinem/rust-cache`).
- `sqlx` com checagem em compilação exige banco ou modo offline (`.sqlx/` versionado).
