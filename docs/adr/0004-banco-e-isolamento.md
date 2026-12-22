# ADR-0004 — Banco de dados e isolamento por usuário

- Status: Aceita
- Data: 2026-12-17
- Requisitos relacionados: RNF-09, RF-01, RF-11 ([plano RF-01](../plans/RF-01.md))

## Contexto

O [ADR-0001](./0001-stack.md) escolheu PostgreSQL 17 com `sqlx`, mas não decidiu como cada usuário fica restrito aos próprios dados (RNF-09), como os IDs são gerados nem quando as migrations rodam. O RF-01 cria as primeiras tabelas, então essas decisões precisam existir antes dele.

## Opções consideradas

**Isolamento por usuário**
1. Na aplicação: todo método de repositório recebe o `UsuarioId` da sessão e filtra por `user_id` no SQL.
2. Row-Level Security (RLS) do Postgres: o banco aplica o filtro a partir de uma variável definida em cada transação (`SET LOCAL app.user_id`).
3. As duas juntas.

**Geração de IDs**
1. UUID gerado no banco (`gen_random_uuid()`).
2. UUID gerado na aplicação (crate `uuid`).
3. UUID v7 (ordenado por data de criação).

**Execução das migrations**
1. Manual, com `sqlx migrate run`.
2. Automática, na inicialização da API (`sqlx::migrate!`).

## Decisão

**Isolamento na aplicação (opção 1).**
- Todo método de repositório recebe `UsuarioId`. Não existe `buscar_por_id(id)` sem usuário ([07 §4](../07-BACKEND-ARCHITECTURE.md)).
- O `UsuarioId` vem só do extrator `UsuarioAutenticado` (sessão), nunca do corpo, da URL ou de um cabeçalho da requisição.
- Recurso de outro usuário responde **404**, igual a recurso inexistente.
- Cada entidade com dono tem teste de integração de acesso cruzado: o usuário B não lê, altera, lista nem exclui dados do usuário A (QG-02).
- RLS fica fora do MVP. Pode voltar como defesa extra num ADR novo, se o app passar a ter mais de um serviço acessando o banco.

**IDs:** UUID aleatório (v4), gerado na aplicação com o crate `uuid`, para que o domínio crie a entidade já com ID antes de gravar. A ordem dos registros vem sempre de `created_at`, nunca do ID. UUID v7 foi descartado por decisão do André: o ganho (índice mais compacto) não pesa no volume do MVP.

**Migrations:**
- Arquivos SQL em `backend/migrations/`, numerados (`0001_criar_usuarios.sql`), só de avanço: migration publicada nunca é editada; correção é uma migration nova.
- A API aplica as migrations pendentes ao iniciar (`sqlx::migrate!`), antes de aceitar requisições. Falha na migration impede a API de subir.
- Os metadados do modo offline do `sqlx` (`backend/.sqlx/`) são versionados, e o CI confere que estão atualizados (QG-02, itens 2.12 e 2.13).

**Convenções de schema:** nomes de tabelas e colunas em inglês e `snake_case` ([04](../04-DATA-MODEL.md)); `timestamptz` para datas; chaves estrangeiras com índice; restrições de unicidade no banco além da validação na aplicação.

## Consequências

**Positivas**
- Uma regra simples de explicar e revisar: "todo repositório recebe `UsuarioId`".
- O `sqlx` continua usando um pool comum, sem configurar variável de sessão em cada transação.
- `docker compose up` deixa o banco com o schema certo, sem passo manual.

**Negativas / riscos**
- Esquecer o filtro numa consulta vaza dados. Mitigações: assinatura dos repositórios exige `UsuarioId`, teste de acesso cruzado obrigatório por entidade e o item de isolamento no checklist do PR.
- Migration automática na inicialização exige cuidado quando houver mais de uma instância da API (o `sqlx` usa um lock no banco para evitar execução dupla). Rever no deploy.
- UUID aleatório deixa o índice da chave primária menos compacto que um ID sequencial. Irrelevante no volume do MVP.
