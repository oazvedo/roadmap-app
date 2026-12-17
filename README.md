# Career Roadmap AI

App web de progressão de carreira com IA. Você informa o cargo-alvo, a IA monta um roadmap em fases e tarefas, e o app acompanha seu progresso com notas diárias, checklist de skills, entrevistas simuladas e resumos de portfólio.

Usa **BYOK (Bring Your Own Key)**: cada usuário configura a própria chave de API de LLM (Anthropic, OpenAI, xAI ou compatível com OpenAI).

> Status: em construção (marco M1 — Fundação).

## Stack

- **Backend:** Rust (axum, sqlx), arquitetura em camadas `api`, `application`, `domain`, `infra`
- **Frontend:** React + TypeScript (Vite), Untitled UI, arquitetura baseada em features
- **Banco:** PostgreSQL 17 em Docker

## Pré-requisitos

WSL Ubuntu (ou Linux/macOS) com Docker, Rust (`rustup`) e Node LTS. Lista completa em [docs/09-ENVIRONMENT-AND-DOCKER.md](./docs/09-ENVIRONMENT-AND-DOCKER.md).

## Como rodar

```bash
cp .env.example .env            # ajuste os valores
docker compose up -d            # sobe o banco e a API
docker compose ps               # aguarde o status "healthy"
curl localhost:8080/health      # {"status":"ok","database":"ok"}
```

Depois de mudar o código do backend, use `docker compose up -d --build`.

### Backend fora do Docker

Mais rápido para desenvolver:

```bash
docker compose stop api         # libera a porta 8080
cd backend
cargo run -p api                # API em http://localhost:8080
curl localhost:8080/health      # {"status":"ok","database":"ok"}
cargo test --workspace          # precisa do Postgres rodando e do .env na raiz
```

O frontend entra no mesmo `docker compose up -d` quando o esqueleto dele for criado (plano M1).

## Documentação

Comece por [docs/00-INDEX.md](./docs/00-INDEX.md). Regras de desenvolvimento em [docs/10-PRACTICES.md](./docs/10-PRACTICES.md).
