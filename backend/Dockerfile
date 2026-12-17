# syntax=docker/dockerfile:1

# Manter a mesma versão do rust-toolchain.toml.
FROM rust:1.100.1-slim-bookworm AS compilacao
WORKDIR /app
COPY . .
# Os caches do BuildKit evitam recompilar as dependências a cada mudança no código.
# O binário é copiado para fora porque o cache não faz parte da imagem.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked -p api \
    && cp target/release/api /usr/local/bin/api

FROM debian:bookworm-slim
# curl: usado pelo healthcheck do docker-compose.yml.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home api
COPY --from=compilacao /usr/local/bin/api /usr/local/bin/api
USER api
EXPOSE 8080
CMD ["api"]
