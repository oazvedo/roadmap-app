# Career Roadmap AI

App web de progressão de carreira com IA. Você informa o cargo-alvo, a IA monta um roadmap em fases e tarefas, e o app acompanha seu progresso com notas diárias, checklist de skills, entrevistas simuladas e resumos de portfólio.

Usa **BYOK (Bring Your Own Key)**: cada usuário configura a própria chave de API de LLM (Anthropic, OpenAI, xAI ou compatível com OpenAI).

> Status: em construção. Prontos: login (RF-01) e chave de IA (RF-02).

## Stack

- **Backend:** Rust (axum, sqlx), arquitetura em camadas `api`, `application`, `domain`, `infra`
- **Frontend:** React + TypeScript (Vite), Untitled UI, arquitetura baseada em features
- **Banco:** PostgreSQL 17 em Docker

## Pré-requisitos

WSL Ubuntu (ou Linux/macOS) com Docker, Rust (`rustup`) e Node LTS. Lista completa em [docs/09-ENVIRONMENT-AND-DOCKER.md](./docs/09-ENVIRONMENT-AND-DOCKER.md).

## Como rodar

```bash
cp .env.example .env            # ajuste os valores
openssl rand -base64 32         # cole em KEK_BASE64 no .env; sem ela a API não sobe
docker compose up -d            # sobe o banco, a API e o frontend
docker compose ps               # aguarde o status "healthy"
```

Abra http://localhost:5173. A API fica em http://localhost:8080.

Mudanças em `frontend/src` aparecem na hora. Depois de mudar o backend ou as dependências do frontend, use `docker compose up -d --build`.

### Backend fora do Docker

Mais rápido para desenvolver:

```bash
docker compose stop api         # libera a porta 8080
cd backend
cargo run -p api                # API em http://localhost:8080
curl localhost:8080/health      # {"status":"ok","database":"ok"}
cargo test --workspace          # precisa do Postgres rodando e do .env na raiz
```

### Frontend fora do Docker

```bash
docker compose stop web         # libera a porta 5173
cd frontend
npm install
npm run dev                     # http://localhost:5173
npm run lint && npm run format:check && npm run typecheck && npm test
```

## Verificações antes do commit

Com `gitleaks` e `lefthook` instalados ([docs/09](./docs/09-ENVIRONMENT-AND-DOCKER.md)), ative os hooks uma vez com `lefthook install`. As mesmas verificações rodam no CI em todo PR.

## Documentação

Comece por [docs/00-INDEX.md](./docs/00-INDEX.md). Regras de desenvolvimento em [docs/10-PRACTICES.md](./docs/10-PRACTICES.md).
