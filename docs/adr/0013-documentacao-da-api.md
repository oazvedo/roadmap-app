# ADR-0013: Documentação da API com OpenAPI e Swagger UI

- Status: Aceito
- Data: 2026-12-30

## Contexto
Não havia como ver nem testar a API sem ler o código.

## Opções consideradas
1. `utoipa` com `utoipa-axum`: o documento nasce das rotas e dos DTOs.
2. Arquivo OpenAPI escrito à mão: desatualiza.

## Decisão
Opção 1, com o Swagger UI em `/swagger-ui` e o JSON em `/api-docs/openapi.json`. Os arquivos do Swagger vão embutidos (`vendored`), para o build não baixar nada.

Só liga com `API_DOCS_ENABLED=true`; o padrão é desligado. Ligada, a API também aceita a própria origem local nas requisições que alteram dados, para o "Try it out" funcionar.

## Consequências
- Rota nova entra com `#[utoipa::path]` e `routes!`.
- Não ligar em produção: expõe o mapa da API.
