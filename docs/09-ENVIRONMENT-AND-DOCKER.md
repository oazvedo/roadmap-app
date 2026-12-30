# 09 — Ambiente de Desenvolvimento e Docker

## 1. Ambiente

- Pasta do projeto: `/home/andre/projects/roadmap-app` (Windows: `\\wsl.localhost\Ubuntu\home\andre\projects\roadmap-app`).
- Rodar tudo **dentro do WSL Ubuntu**: Rust (via `rustup`), Node LTS, Docker.
- `docker compose up -d` sobe banco, API e web juntos, **sem passos manuais** ([ADR-0008](./adr/0008-docker-compose-completo.md)).
- Segredos nunca no Git: `.env` no `.gitignore` e `.env.example` versionado com valores falsos.

Ferramentas de linha de comando:

```bash
rustup component add clippy rustfmt llvm-tools-preview
cargo install sqlx-cli --no-default-features --features rustls,postgres
cargo install cargo-llvm-cov cargo-deny
```

Hooks de pre-commit (QG-01), com [gitleaks](https://github.com/gitleaks/gitleaks/releases) e [lefthook](https://github.com/evilmartians/lefthook/releases) no `PATH`:

```bash
lefthook install      # uma vez por clone
```

## 2. Estrutura do repositório

```text
roadmap-app/
  backend/                      # workspace Rust (ver 07)
  frontend/                     # React + Vite (ver 08)
  docs/                         # specs, ADRs, práticas
  evals/                        # golden datasets de IA (QG-04)
  prompts/                      # prompts versionados (RNF-12)
  schemas/                      # JSON Schemas de saída de LLM (RNF-13)
  docker-compose.yml
  .env.example
  .gitignore
  .github/
    workflows/ci.yml
    pull_request_template.md
  CLAUDE.md                     # instruções para agentes, apontando para docs/
```

## 3. Serviços no Docker

```yaml
# docker-compose.yml
services:
  db:
    image: postgres:17-alpine
    container_name: roadmap-db
    restart: unless-stopped
    environment:
      POSTGRES_USER: ${POSTGRES_USER}
      POSTGRES_PASSWORD: ${POSTGRES_PASSWORD}
      POSTGRES_DB: ${POSTGRES_DB}
    ports:
      - "${POSTGRES_PORT:-5432}:5432"
    volumes:
      - roadmap-db-data:/var/lib/postgresql/data
    healthcheck:
      # -h 127.0.0.1: durante a inicialização o Postgres só escuta no socket local;
      # testar por TCP evita marcar "healthy" antes de o banco ser criado.
      test: ["CMD-SHELL", "pg_isready -h 127.0.0.1 -U ${POSTGRES_USER} -d ${POSTGRES_DB}"]
      interval: 5s
      timeout: 3s
      retries: 10

  api:
    build: ./backend
    container_name: roadmap-api
    restart: unless-stopped
    # Repassa o sinal de parada; sem isto o "docker compose down" espera 10 s.
    init: true
    depends_on:
      db:
        condition: service_healthy
    environment:
      DATABASE_URL: postgres://${POSTGRES_USER}:${POSTGRES_PASSWORD}@db:5432/${POSTGRES_DB}
      API_PORT: 8080
      API_DOCS_ENABLED: ${API_DOCS_ENABLED:-false}
      CORS_ALLOWED_ORIGIN: ${CORS_ALLOWED_ORIGIN}
      SESSION_TTL_HOURS: ${SESSION_TTL_HOURS:-24}
      SESSION_MAX_DAYS: ${SESSION_MAX_DAYS:-30}
      RUST_LOG: ${RUST_LOG:-info}
    ports:
      - "${API_PORT:-8080}:8080"
    healthcheck:
      test: ["CMD", "curl", "--fail", "--silent", "http://127.0.0.1:8080/health"]
      interval: 10s
      timeout: 5s
      retries: 5
      start_period: 5s

  web:
    build: ./frontend
    container_name: roadmap-web
    restart: unless-stopped
    init: true
    depends_on:
      api:
        condition: service_healthy
    environment:
      VITE_API_BASE_URL: ${VITE_API_BASE_URL}
    ports:
      - "5173:5173"
    volumes:
      - ./frontend/src:/app/src:ro
      - ./frontend/public:/app/public:ro
    healthcheck:
      test: ["CMD", "wget", "--quiet", "--spider", "http://127.0.0.1:5173/"]
      interval: 10s
      timeout: 5s
      retries: 5
      start_period: 10s

volumes:
  roadmap-db-data:
```

As imagens são definidas em `backend/Dockerfile` e `frontend/Dockerfile`. O `web` é o servidor de desenvolvimento do Vite com `src/` e `public/` montados como volume: mudanças nessas pastas aparecem na hora. Mudanças no backend, nas dependências ou na configuração do frontend exigem `--build`.

## 4. Variáveis de ambiente

```dotenv
# .env.example — copie para .env e troque os valores
POSTGRES_USER=roadmap
POSTGRES_PASSWORD=change-me
POSTGRES_DB=roadmap
POSTGRES_PORT=5432

# usado pelo backend e pelo sqlx-cli fora do Docker (no Compose, a API usa as variáveis POSTGRES_*)
DATABASE_URL=postgres://roadmap:change-me@localhost:5432/roadmap

# API
API_PORT=8080
API_DOCS_ENABLED=true
CORS_ALLOWED_ORIGIN=http://localhost:5173
SESSION_TTL_HOURS=24
SESSION_MAX_DAYS=30

# BYOK (RNF-01): chave mestra (KEK) em base64, 32 bytes. Nunca reaproveitar entre ambientes.
KEK_BASE64=
KEK_VERSION=1

# Logs
RUST_LOG=info

# Frontend (Vite)
VITE_API_BASE_URL=http://localhost:8080
```

- Gerar uma KEK local: `openssl rand -base64 32`. A API **não sobe** sem `KEK_BASE64` válida (base64 de 32 bytes); o banco (`docker compose up -d db`) sobe sem ela.
- A KEK de produção fica no secret manager da hospedagem, nunca em arquivo.
- Chave de LLM para evals no CI fica em *secret* do GitHub, nunca é chave BYOK de usuário (QG-04).

## 5. Comandos do dia a dia

| Ação | Comando |
|---|---|
| Subir tudo | `docker compose up -d` |
| Subir tudo após mudar o backend ou as dependências do frontend | `docker compose up -d --build` |
| Subir só o banco | `docker compose up -d db` |
| Ver logs da API | `docker compose logs -f api` |
| Aplicar migrations | `cd backend && sqlx migrate run` |
| Nova migration | `cd backend && sqlx migrate add create_notes` |
| Rodar API fora do Docker | `docker compose stop api && cd backend && cargo run -p api` |
| Testes backend | `cd backend && cargo test --workspace` |
| Atualizar metadados offline do sqlx | `cd backend && cargo sqlx prepare --workspace` |
| Rodar web fora do Docker | `docker compose stop web && cd frontend && npm install && npm run dev` |
| Testes web | `cd frontend && npm test` |
| Parar tudo | `docker compose down` (dados preservados no volume) |
| Zerar banco local | `docker compose down -v` (apaga o volume) |

## 6. Testes de integração com banco

- `#[sqlx::test]` cria um banco temporário por teste, aplica as migrations e apaga no fim. Usa o `DATABASE_URL` (o Postgres do Docker local ou o *service container* do CI).
- O usuário do banco de desenvolvimento precisa de permissão para criar bancos (o usuário padrão da imagem já tem).
- No CI, o Postgres sobe como `services: postgres` no GitHub Actions (ver [05](./05-QUALITY-GATES.md)).
