# 03 — Requisitos Não Funcionais e Segurança

## Resumo

| ID | Categoria | Requisito | Prioridade |
|---|---|---|---|
| RNF-01 | Segurança BYOK | Criptografia da chave em repouso (AES-256-GCM / envelope encryption) | Must |
| RNF-02 | Segurança BYOK | Chave nunca retornada em texto puro após salva; mascarada na UI | Must |
| RNF-03 | Segurança BYOK | Chave nunca registrada em logs, erros ou telemetria | Must |
| RNF-04 | Segurança BYOK | Rotação e revogação simples; rotação de chave mestra | Must |
| RNF-05 | Segurança | Proteção SSRF na busca de links de evidência; validação de entrada | Must |
| RNF-06 | Performance | Geração de roadmap < 90 s (p95), com feedback progressivo, timeout e retry | Must |
| RNF-07 | Performance | Operações comuns (CRUD) com p95 < 500 ms no backend | Should |
| RNF-08 | Performance | Respostas conversacionais (entrevista) com streaming de tokens | Should |
| RNF-09 | Privacidade | Isolamento estrito de dados por usuário | Must |
| RNF-10 | Privacidade | Dados do usuário não usados para treino nem compartilhados | Must |
| RNF-11 | Privacidade | Exportação e exclusão de dados (LGPD) | Must |
| RNF-12 | LLM | Camada de abstração de provedores agnóstica | Must |
| RNF-13 | LLM | Saídas JSON estruturadas com validação de schema | Must |
| RNF-14 | LLM | Tratamento de erros: chave inválida, rate limit, cota, timeout, indisponibilidade | Must |
| RNF-15 | LLM | Registro de uso (tokens, latência, custo estimado) sem conteúdo sensível | Should |
| RNF-16 | Segurança | Transporte HTTPS/TLS 1.2+, cabeçalhos de segurança, CSRF, rate limiting | Must |
| RNF-17 | Usabilidade | Interface web responsiva, pt-BR, acessível (WCAG 2.1 AA nos fluxos principais); regras do celular em [11 §7.7](./11-VISUAL-IDENTITY.md#77-acessibilidade-no-celular-rnf-17) | Should |
| RNF-18 | Observabilidade | Logs estruturados com correlação por requisição e sem dados sensíveis | Must |
| RNF-19 | Confiabilidade | Backups do banco e restauração testada | Should |
| RNF-20 | Manutenibilidade | Cobertura de testes conforme QG-02; módulos críticos desacoplados | Must |

---

## 1. Segurança e BYOK

### RNF-01 — Criptografia em repouso

- Algoritmo: **AES-256-GCM** (criptografia autenticada: garante confidencialidade e integridade).
- **Envelope encryption**:
  1. Para cada chave de API salva, gerar uma **DEK** (Data Encryption Key) aleatória de 256 bits.
  2. Criptografar a chave de API com a DEK (AES-256-GCM, IV/nonce único de 96 bits por operação).
  3. Criptografar a DEK com a **KEK** (Key Encryption Key) mestra.
  4. Persistir: `ciphertext`, `iv`, `auth_tag`, `encrypted_dek`, `dek_iv`, `dek_auth_tag`, `kek_version`.
- A KEK fica fora do banco: variável de ambiente segura, secret manager do provedor de hospedagem ou KMS.
- **AAD (dados autenticados adicionais):** `user_id` + `provider`, para impedir que um registro criptografado seja reaproveitado para outro usuário.
- Nunca reutilizar nonce com a mesma chave.

**Critérios de verificação**
- Teste unitário: criptografar e descriptografar retorna o valor original.
- Teste unitário: alterar 1 byte do ciphertext, tag ou AAD faz a descriptografia falhar.
- Teste de integração: inspeção direta do banco mostra apenas dados cifrados.

### RNF-02 — Nunca retornar a chave em texto puro

- Após salvar, endpoints retornam somente `masked_key` (ex.: `sk-••••7f3a`).
- A descriptografia ocorre **apenas no servidor**, no momento da chamada ao provedor, em memória, e o valor não é mantido em cache persistente.
- O frontend nunca recebe a chave completa; o campo de edição começa vazio.

### RNF-03 — Nunca logar a chave

- Redação automática em logs para padrões de chave (`sk-`, `sk-ant-`, `xai-` e as do Gemini, cabeçalhos `Authorization`, `x-api-key`).
- Mensagens de erro de provedores são normalizadas antes de logar/exibir.
- Ferramentas de telemetria/erro (ex.: Sentry) com scrubbing de cabeçalhos e corpos sensíveis.
- Teste automatizado: salvar chave e executar chamadas; varrer logs capturados procurando a chave em texto puro → deve encontrar 0 ocorrências.

### RNF-04 — Rotação e revogação

- **Rotação pelo usuário:** substituir a chave; a anterior é apagada do armazenamento.
- **Revogação pelo usuário:** remover a configuração; material criptografado é excluído.
- **Chave inválida detectada em uso:** marcar configuração como `invalid` e pedir nova chave.
- **Rotação da KEK:** versionar KEK (`kek_version`); job de re-criptografia reembrulha as DEKs sem expor as chaves de API.

### RNF-05 — Segurança de aplicação

- Toda entrada validada no servidor (tamanho, tipo, formato).
- Busca de links de evidência (RF-08):
  - apenas `https://`;
  - resolver DNS e bloquear faixas privadas, loopback, link-local e metadata (ex.: `169.254.169.254`), inclusive após redirecionamentos (máx. 3);
  - limite de tamanho e tempo; sem executar JavaScript.
- Proteção contra XSS: sanitizar Markdown gerado pela IA antes de renderizar.
- Proteção contra prompt injection: conteúdo de notas, links, vagas coladas e respostas do usuário é tratado como **dado**, delimitado e nunca como instrução de sistema.
- Rate limiting por usuário nos endpoints que chamam LLM.

### RNF-16 — Transporte e sessão

- HTTPS obrigatório; HSTS.
- Cookies de sessão `HttpOnly`, `Secure`, `SameSite=Lax`, com sessão guardada no servidor ([ADR-0006](./adr/0006-autenticacao-e-sessao.md)).
- Cabeçalhos: `Content-Security-Policy`, `X-Content-Type-Options`, `Referrer-Policy`.
- Proteção CSRF em requisições que alteram estado: `SameSite=Lax` mais conferência do cabeçalho `Origin` ([ADR-0006](./adr/0006-autenticacao-e-sessao.md)).

---

## 2. Performance

### RNF-06 — Geração de roadmap

| Métrica | Meta |
|---|---|
| Tempo total de geração (p95) | < 90 s (era 30 s; revista com o EVAL-01: p95 de 69,5 s e mediana de 30 s com `grok-4.7` em `low`) |
| Primeiro feedback de progresso na UI | < 1 s após solicitar |
| Timeout por tentativa | 120 s ([ADR-0011](./adr/0011-geracao-estruturada.md)) |
| Tentativas automáticas | 1 retry para saída inválida; retry com backoff para 429/5xx (máx. 2) |

- Feedback progressivo: streaming (SSE ou streaming HTTP) com as etapas nomeadas no RF-03. No MVP as etapas são estimadas na tela ([ADR-0005](./adr/0005-progresso-da-geracao.md)).
- Se o provedor não suportar streaming, a UI mostra progresso por etapas e tempo decorrido.
- Cancelamento: o usuário pode cancelar a geração; a chamada ao provedor é abortada.

### RNF-07 — Operações comuns

- Listagens paginadas (padrão 20 itens).
- Índices conforme 04-DATA-MODEL.md.

### RNF-08 — Entrevista simulada

- Primeira parte da resposta da IA exibida em até 3 s (p95) quando houver streaming.

---

## 3. Privacidade

### RNF-09 — Isolamento por usuário

- Toda consulta a dados de domínio filtra por `user_id` do usuário autenticado (na camada de repositório/serviço, não só no controller).
- Acesso a recurso de outro usuário retorna **404** (não revela existência) ou 403, de forma consistente.
- Row-Level Security no banco não é usada no MVP; o isolamento fica na aplicação ([ADR-0004](./adr/0004-banco-e-isolamento.md)).
- Testes de integração obrigatórios de acesso cruzado para cada entidade.

### RNF-10 — Uso de dados

- O app não usa dados dos usuários para treinar modelos.
- Dados enviados ao provedor de LLM: apenas o necessário para a funcionalidade, usando a chave do próprio usuário; termos do provedor se aplicam.
- Quando o provedor pode usar os dados enviados, como o Google no plano gratuito do Gemini, o app avisa antes de salvar a chave (RF-02) e na Política de Privacidade.
- Sem venda ou compartilhamento com terceiros. Analytics, se houver, sem conteúdo de notas ou prompts.
- Política de privacidade clara no app.

### RNF-11 — LGPD

- Exportação de dados em JSON (RF-11).
- Exclusão de conta com remoção em cascata (RF-11).
- Consentimento explícito no cadastro.

---

## 4. Abstração de provedores de LLM

### RNF-12 — Interface agnóstica

Interface conceitual (independente de linguagem):

~~~text
interface LlmProvider {
  id: "anthropic" | "openai" | "xai" | "gemini" | "openai_compatible"
  testKey(config): Promise<{ ok: boolean, error?: LlmError }>
  generateStructured<T>(request: { system, prompt, schema, maxTokens, timeoutMs }): Promise<T>
  streamText(request: { system, messages, maxTokens }): AsyncIterable<Chunk>
}
~~~

- Casos de uso (roadmap, bloqueios, skills, entrevista, portfólio) dependem só dessa interface.
- Novos provedores são adicionados implementando um adapter, sem alterar casos de uso.
- Prompts ficam versionados em arquivos (`prompts/<feature>/vN.md`) para permitir avaliação (EDD, ver 05 e 06).

### RNF-13 — Saídas estruturadas

- Toda funcionalidade que precisa de dados estruturados pede JSON conforme **JSON Schema** (ou schema equivalente, ex.: Zod/Pydantic/JSON Schema .NET).
- Usar modo JSON/structured outputs/tool calling do provedor quando disponível.
- Pipeline de parsing:
  1. Extrair JSON (remover cercas de código Markdown, se houver).
  2. Parsear; falha → erro `invalid_output`.
  3. Validar contra schema; falha → erro `schema_violation` com detalhes internos.
  4. Validar regras de negócio (ex.: 3–8 fases, IDs referenciados existem).
  5. Se inválido: 1 retry com a mensagem de erro de validação; se falhar, retornar erro amigável.
- Nada parcialmente inválido é persistido.

### RNF-14 — Tratamento de erros

| Situação | Código interno | Comportamento | Mensagem ao usuário |
|---|---|---|---|
| Chave inválida/revogada (401; 403 só no teste da chave) | `invalid_key` | Marcar config `invalid`; sem retry | "Sua chave de IA foi recusada. Atualize a chave nas configurações." |
| Pedido recusado na geração (403) | `request_refused` | Sem retry; não muda o status da chave | "O provedor de IA recusou este pedido. Mude o texto e tente de novo. Se continuar, confira as permissões da sua chave no provedor." |
| Rate limit (429) | `rate_limited` | Retry com backoff exponencial respeitando `Retry-After` (máx. 2) | "Limite de requisições do provedor atingido. Tente novamente em instantes." |
| Cota/créditos esgotados | `quota_exceeded` | Sem retry | "Sua cota ou créditos no provedor acabaram." |
| Timeout | `timeout` | Sem retry | "O provedor demorou demais para responder." |
| Provedor indisponível (5xx) | `provider_unavailable` | Retry com backoff (máx. 2) | "O provedor de IA está indisponível no momento." |
| Saída inválida | `invalid_output` / `schema_violation` | 1 retry com correção | "Não foi possível interpretar a resposta da IA. Tente novamente." |
| Contexto excedido | `context_too_large` | Reduzir contexto (notas mais recentes) e tentar 1 vez | "Há conteúdo demais para analisar de uma vez." |

- Erros são normalizados pelos adapters; casos de uso não conhecem códigos específicos de cada provedor.

### RNF-15 — Registro de uso

- Registrar por chamada: usuário, funcionalidade, provedor, modelo, tokens de entrada/saída (quando informados), latência, status e versão do prompt.
- **Não** registrar prompt completo, resposta completa, notas ou chave.

---

## 5. Observabilidade e confiabilidade

### RNF-18 — Logs

- Logs estruturados (JSON) com `request_id`, `user_id` (ou hash), rota, status e duração.
- Níveis: `info` para fluxo, `warn` para erros esperados de provedor, `error` para falhas internas.

### RNF-19 — Backups

- Backup diário do banco; teste de restauração pelo menos uma vez antes do lançamento.

---

## 6. Matriz de rastreabilidade RNF × testes

| RNF | Tipo de teste | Gate |
|---|---|---|
| RNF-01 a RNF-04 | Unitário (cripto), integração (persistência), varredura de logs | QG-02 (≥ 85% no módulo) |
| RNF-05 | Unitário/integração (SSRF, sanitização) | QG-02 |
| RNF-06 | Teste de integração com provedor mockado + medição manual/carga leve | QG-02 |
| RNF-09 | Integração de acesso cruzado | QG-02 |
| RNF-13, RNF-14 | Unitário do parser/validador com fixtures de respostas válidas/inválidas | QG-02, QG-04 |
| RNF-11 | Integração (exportação sem chave, exclusão em cascata) | QG-02 |
