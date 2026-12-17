# ADR-0008 — Ambiente local completo no Docker Compose

- Status: Aceita
- Data: 2026-12-17
- Requisitos relacionados: CA-M1.9 ([plano M1](../plans/M1-fundacao.md))

## Contexto

Só o Postgres rodava em container. Para abrir o app era preciso subir o banco, a API e o frontend em terminais separados, com Rust e Node instalados.

## Opções consideradas

1. Só o banco no Docker; API e frontend direto na máquina.
2. Banco, API e frontend no Docker Compose, iniciando juntos.

## Decisão

Opção 2. `docker compose up -d` inicia tudo:

- **`db`:** Postgres 17.
- **`api`:** imagem em dois estágios (`backend/Dockerfile`), iniciada depois que o banco fica `healthy`.
- **`web`:** servidor do Vite com o código montado como volume, para manter a atualização automática. Entra no PR do esqueleto do frontend, quando existir código para rodar.

Dentro do Compose, a API acessa o banco por `db:5432`, e o `DATABASE_URL` é montado a partir das variáveis `POSTGRES_*`. O `DATABASE_URL` do `.env` continua valendo para rodar a API e os testes fora do Docker.

Rodar `cargo run` direto na máquina continua suportado, com `docker compose up -d db`.

## Consequências

**Positivas**
- Um comando abre o app inteiro; não exige Rust nem Node para só usar.
- A imagem da API serve de base para o deploy.

**Negativas / riscos**
- Mudança no código Rust só aparece depois de `docker compose up -d --build`. Para desenvolver o backend, `cargo run` é mais rápido.
- A versão do Rust fica em dois lugares (`rust-toolchain.toml` e `Dockerfile`) e precisa ser atualizada nos dois.
- A senha do Postgres entra numa URL: caracteres como `@`, `/` e `#` quebram a conexão.
