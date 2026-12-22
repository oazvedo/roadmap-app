# 06 — Metodologia e Fluxo de Trabalho

> Objetivo: entregar o MVP rápido, sozinho, com qualidade verificável, usando agentes de código (Claude Code / Cursor) guiados pela spec.

## 1. Spec-Driven Development (SDD) como base

**Ideia:** a especificação é escrita **antes** do código e é a fonte da verdade. O código, os testes e os prompts são derivados dela. Agentes de IA recebem a spec como contexto e são avaliados contra ela.

**Princípios**
1. Nenhuma feature começa sem `RF-xx` com critérios de aceite.
2. Se a implementação precisar divergir, **atualize a spec primeiro**.
3. Todo PR cita os IDs da spec (QG-03).
4. A spec é versionada junto com o código.

**Artefatos SDD neste projeto**
| Artefato | Onde |
|---|---|
| Visão e escopo | `docs/01-VISION-AND-SCOPE.md` |
| Requisitos funcionais + BDD | `docs/02-FUNCTIONAL-SPECS.md` |
| Requisitos não funcionais | `docs/03-NON-FUNCTIONAL-AND-SECURITY.md` |
| Modelo de dados | `docs/04-DATA-MODEL.md` |
| Plano técnico por feature | descrição do PR ou `docs/plans/RF-xx.md` |
| Lista de tarefas por feature | checklist no PR |

### 1.1 SDD x Eval-Driven Development

Na ligação surgiu a dúvida entre "spec-driven" e "evolved-driven" development. O termo consolidado mais próximo é **Eval-Driven Development (EDD)**, usado principalmente em produtos com IA/LLMs. A recomendação é **SDD como base + EDD como complemento para as partes de IA**.

| Aspecto | Spec-Driven Development (SDD) | Eval-Driven Development (EDD) |
|---|---|---|
| Fonte da verdade | Documento de especificação com requisitos e critérios | Conjunto de avaliações (evals) com casos e métricas |
| Melhor para | Comportamento determinístico: regras, fluxos, segurança, dados | Comportamento probabilístico: qualidade de prompts e saídas de LLM |
| Como verifica | Testes que passam/falham, revisão contra a spec | Métricas agregadas (taxa de schema válido, nota de rubrica) sobre um dataset |
| Risco se usado sozinho | Não mede bem a qualidade subjetiva das respostas da IA | Pode perder regras de negócio, segurança e escopo |
| Neste projeto | Base para tudo | Roadmap, bloqueios, skills, evidências, entrevista, portfólio (QG-04) |

---

## 2. TDD para módulos críticos

**Onde aplicar (obrigatório):**
- Criptografia BYOK e mascaramento/redação (RNF-01 a RNF-04).
- Parser/validador de respostas de LLM e normalização de erros de provedor (RNF-13, RNF-14).
- Regras de progresso, aceite de fases e validação de skills (RF-04, RF-07, RF-08).
- Isolamento por usuário na camada de dados (RNF-09).

**Ciclo Red → Green → Refactor**
1. **Red:** escrever um teste pequeno que falha, baseado em um `CA-xx.y` ou regra da spec.
2. **Green:** implementar o mínimo para passar.
3. **Refactor:** melhorar o código mantendo os testes verdes.

**Exemplo (pseudocódigo) — cripto BYOK**
~~~text
teste "descriptografar retorna a chave original":
  cfg = encrypt("sk-test-1234", userId="u1", provider="anthropic")
  assert decrypt(cfg, userId="u1", provider="anthropic") == "sk-test-1234"

teste "falha se o ciphertext for adulterado":
  cfg = encrypt(...)
  cfg.ciphertext[0] ^= 0x01
  assert throws decrypt(cfg)

teste "falha se o AAD (usuário) for diferente":
  cfg = encrypt(..., userId="u1")
  assert throws decrypt(cfg, userId="u2")

teste "máscara mostra apenas os 4 últimos caracteres":
  assert mask("sk-ant-abcdef7f3a") == "sk-ant-••••7f3a"
~~~

**Meta:** ≥ 85% de cobertura nesses módulos (QG-02).

---

## 3. BDD (Gherkin) para fluxos principais

- Os cenários estão em `02-FUNCTIONAL-SPECS.md`, em português, com `# language: pt`.
- Ferramentas: Cucumber (JS/.NET/Java), Reqnroll (.NET), Behave (Python) ou testes de integração escritos no mesmo formato Dado/Quando/Então.
- Cada cenário vira um teste automatizado; o nome do teste cita o RF e o cenário.
- Cenários que chamam LLM usam **provedor fake/mock** com respostas fixas (válidas, inválidas, erros 401/429/5xx). Chamadas reais ficam nos evals (QG-04).

**Exemplo de step (pseudocódigo)**
~~~text
Dado("que tenho uma chave de IA válida configurada", async () => {
  await criarConfiguracaoByok(usuarioAtual, { provider: "fake", status: "valid" });
});
~~~

---

## 4. Metodologias complementares recomendadas

### 4.1 Eval-Driven Development (EDD) para prompts de IA

**Por quê:** a qualidade do roadmap, da validação de skills e do feedback de entrevista não é binária. É preciso medir.

**Como aplicar**
1. Definir o schema de saída e a rubrica da funcionalidade (QG-04).
2. Montar o golden dataset (`evals/<feature>/golden.jsonl`) com casos normais, de borda e adversariais.
3. Rodar o prompt atual e registrar a linha de base.
4. Iterar no prompt (versão nova em `prompts/<feature>/vN+1.md`).
5. Comparar com a linha de base; promover a nova versão só se atender às metas sem regressão.
6. Rodar evals em todo PR que mexa em prompt/schema/parser.

**Formato de caso do dataset**
~~~json
{"id":"EVAL-01-003","input":{"target_role":"Tech Lead","current_role":"Desenvolvedor Pleno","weekly_hours":6},"expect":{"schema":"roadmap.v1","min_phases":3,"max_phases":8,"must_include_topics":["liderança","arquitetura","comunicação"]}}
~~~

### 4.2 ADRs (Architecture Decision Records)

**Por quê:** registrar o porquê das decisões técnicas, útil para retomar o projeto depois e para dar contexto aos agentes.

**Onde:** `docs/adr/NNNN-titulo-curto.md`.

**ADRs iniciais sugeridos**
| ADR | Decisão |
|---|---|
| ADR-0001 | Stack do app (frontend, backend, banco) |
| [ADR-0002](./adr/0002-idioma-do-codigo.md) | Idioma do código |
| [ADR-0003](./adr/0003-criptografia-byok.md) | Criptografia BYOK (AES-256-GCM + envelope encryption, onde guardar a KEK) |
| [ADR-0004](./adr/0004-banco-e-isolamento.md) | Armazenamento (banco relacional, ex.: PostgreSQL) e estratégia de isolamento por usuário |
| [ADR-0005](./adr/0005-progresso-da-geracao.md) | Estratégia de streaming/progresso na geração de roadmap |
| [ADR-0006](./adr/0006-autenticacao-e-sessao.md) | Autenticação e sessão |
| [ADR-0007](./adr/0007-evals.md) | Ferramenta de evals e provedor de referência para CI |
| ADR-0008 | Ambiente local completo no Docker Compose (banco, API e web) |
| [ADR-0009](./adr/0009-identidade-visual-sinal.md) | Identidade visual: paleta Sinal e layout hero (substituída pela ADR-0012) |
| [ADR-0010](./adr/0010-provedores-llm.md) | Provedores de LLM: abstração, cliente HTTP e URL base |
| [ADR-0011](./adr/0011-geracao-estruturada.md) | Geração estruturada: porta, modelos padrão e tentativas |
| [ADR-0012](./adr/0012-identidade-visual-rampa.md) | Identidade visual: Rampa e paleta Azul-tinta e céu |

**Template**
~~~markdown
# ADR-NNNN — Título

- Status: Proposto | Aceito | Substituído por ADR-XXXX
- Data: AAAA-MM-DD
- Requisitos relacionados: RF-xx, RNF-xx

## Contexto
## Opções consideradas
## Decisão
## Consequências (positivas, negativas, riscos)
~~~

### 4.3 Fatias verticais + branches curtas

**Fatia vertical como unidade de entrega:** cada PR de feature leva a mudança de ponta a ponta (migration → domínio → caso de uso → endpoint → tela), em vez de entregar uma camada inteira por vez.

**Organização do código:** a fatia é entregue verticalmente, mas o código fica organizado assim (ADR-0001):
- Backend: camadas `api`, `application`, `domain`, `infra` (um crate cada), com pastas por feature dentro de cada camada. Ver [07](./07-BACKEND-ARCHITECTURE.md).
- Frontend: arquitetura baseada em features (`src/features/<feature>/`). Ver [08](./08-FRONTEND-ARCHITECTURE.md).

**Branches:** branches curtas (≤ 1–2 dias) saindo da `development`, PRs pequenos por fatia, CI sempre verde. A `main` só recebe releases. Regras completas em [10 §4](./10-PRACTICES.md#4-git).

**Por quê para projeto pessoal solo:** feedback rápido, cada fatia entrega valor utilizável e os agentes de código trabalham melhor com escopo pequeno e bem especificado.

---

## 5. Ciclo de vida de uma feature

~~~mermaid
flowchart LR
    A[Spec: RF-xx + CA + BDD] --> B[Revisão da spec]
    B --> C[Plano técnico / ADR se necessário]
    C --> D[BDD: cenários viram testes que falham]
    D --> E[TDD: testes unitários dos módulos críticos]
    E --> F[Código: menor fatia vertical]
    F --> G[QG-01 pre-commit]
    G --> H[QG-02 CI do PR]
    H --> I{Mexeu em IA?}
    I -- sim --> J[QG-04 evals]
    I -- não --> K[QG-03 conformidade com a spec]
    J --> K
    K --> L[Merge na development]
    L --> M[Atualizar status na spec]
~~~

### Passo a passo

| # | Etapa | Entrada | Saída | Pronto quando |
|---|---|---|---|---|
| 1 | **Spec** | Ideia/fatia | `RF-xx` com regras, CA e cenários Gherkin | Spec revisada e sem ambiguidade; dentro do escopo do MVP |
| 2 | **Revisão da spec** | RF + escopo + RNFs + modelo de dados | Ajustes na spec | Coerente com 01, 03 e 04 |
| 3 | **Plano** | Spec | Plano em fatias verticais citando IDs; ADR se houver decisão nova | Plano revisado (sem código) |
| 4 | **BDD** | Cenários Gherkin | Testes de aceitação falhando | Testes escritos e falhando pelo motivo certo |
| 5 | **TDD** | Regras e RNFs críticos | Testes unitários falhando → passando | Regras cobertas; módulos críticos ≥ 85% |
| 6 | **Código** | Testes | Implementação mínima da fatia | BDD e unitários verdes |
| 7 | **Quality Gates** | PR | QG-01, QG-02, QG-04 (se IA), QG-03 | Todos verdes |
| 8 | **Merge** | PR aprovado | Código na `development` | CI da `development` verde |
| 9 | **Atualizar spec** | Resultado | Status do RF atualizado; divergências registradas | Spec reflete o que está em produção |

### Prompts por etapa (Claude Code / Cursor)

**Etapa 3 — Plano**
~~~text
Leia docs/02-FUNCTIONAL-SPECS.md (RF-06) e docs/03-NON-FUNCTIONAL-AND-SECURITY.md.
Proponha um plano em fatias verticais. Para cada fatia, liste IDs atendidos, testes BDD/TDD e mudanças no modelo de dados.
Não escreva código.
~~~

**Etapas 4–5 — Testes primeiro**
~~~text
Escreva os testes BDD dos cenários do RF-06 e os testes unitários das regras de detecção de bloqueio.
Os testes devem falhar. Não implemente a feature ainda.
~~~

**Etapa 6 — Implementação**
~~~text
Implemente o mínimo para os testes do RF-06 passarem, como fatia vertical na feature `bloqueios`
(camadas do backend conforme docs/07, frontend conforme docs/08) e seguindo o guia de legibilidade.
Respeite RNF-09 (isolamento por usuário) e RNF-13 (validação de schema).
~~~

**Etapa 7 — Auditoria**
~~~text
Audite o diff contra docs/ usando o checklist do QG-03. Liste lacunas e desvios de escopo.
~~~

---

## 6. Definition of Ready e Definition of Done

**Definition of Ready (pode começar)**
- [ ] RF com descrição, regras e critérios de aceite.
- [ ] Cenários BDD escritos.
- [ ] Dependências (ex.: BYOK configurado) prontas ou mockadas.
- [ ] Dentro do escopo do MVP.

**Definition of Done (pode fazer merge)**
- [ ] Todos os CA atendidos e testados.
- [ ] Cenários BDD passando.
- [ ] QG-01 a QG-03 verdes; QG-04 verde se aplicável.
- [ ] Sem dados sensíveis em logs.
- [ ] Spec e ADRs atualizados.

---

## 7. Roadmap de execução do MVP (sugestão)

| Marco | Fatias | Resultado |
|---|---|---|
| M1 — Fundação | Setup do repo, CI com QG-01/QG-02, RF-01, ADR-0001/0004/0006 | App com login e pipeline de qualidade |
| M2 — BYOK | RF-02, ADR-0003/0010 | Usuário configura e testa chave com segurança |
| M3 — Roadmap | RF-03, RF-04, RF-19, EVAL-01 | Roadmap gerado, revisado, aceito por fase e excluído |
| M4 — Acompanhamento | RF-13, RF-05, RF-06, EVAL-02 | Menu lateral, diário e detecção de bloqueios |
| M5 — Skills | RF-07, RF-08, EVAL-03/04 | Checklist e validação por evidência |
| M6 — Entrevista, portfólio e painel | RF-09, RF-10, RF-12, EVAL-05/06 | Preparação para entrevistas, resumo de portfólio e painel inicial |
| M7 — LGPD e lançamento | RF-11, RF-14 a RF-18, revisão de segurança, backups | MVP pronto para uso |
