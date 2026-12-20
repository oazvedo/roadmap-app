# Career Roadmap AI — Kit de Especificação (Spec-Driven Development)

> **Status:** Rascunho v1 · **Idioma:** pt-BR · **Metodologia base:** Spec-Driven Development (SDD) + TDD + BDD + Quality Gates

## 1. O que é este kit

Este diretório contém a especificação completa do **MVP** do projeto pessoal **Career Roadmap AI**: um app web-first de progressão de carreira que usa **BYOK (Bring Your Own Key)**. O usuário configura a própria chave de API de LLM (Claude, OpenAI/GPT, xAI/Grok etc.), então a operação não tem custo de API para o dono do app.

A spec é a **fonte da verdade**. Código, testes, prompts e PRs devem referenciar os IDs definidos aqui (`RF-xx`, `RNF-xx`, `CA-xx`, `QG-xx`).

## 2. Mapa de arquivos

| Arquivo | Conteúdo | Quando consultar |
|---|---|---|
| [00-INDEX.md](./00-INDEX.md) | Visão geral do kit e como usar | Início de qualquer sessão |
| [01-VISION-AND-SCOPE.md](./01-VISION-AND-SCOPE.md) | Visão, personas, escopo do MVP, fora de escopo, métricas | Antes de planejar qualquer feature |
| [02-FUNCTIONAL-SPECS.md](./02-FUNCTIONAL-SPECS.md) | Requisitos funcionais RF-01 a RF-12, critérios de aceite e cenários BDD (Gherkin) | Ao especificar/implementar uma feature |
| [03-NON-FUNCTIONAL-AND-SECURITY.md](./03-NON-FUNCTIONAL-AND-SECURITY.md) | RNF-xx: segurança BYOK, performance, privacidade, abstração de LLM | Em toda feature que toca chave, dados ou LLM |
| [04-DATA-MODEL.md](./04-DATA-MODEL.md) | Entidades, campos, restrições, índices e diagrama ER | Ao criar/alterar schema ou migrations |
| [05-QUALITY-GATES.md](./05-QUALITY-GATES.md) | Quality Gates QG-01 a QG-04, comandos e critérios de bloqueio | Antes de commit, em PR e antes do merge |
| [06-METHODOLOGY-AND-WORKFLOW.md](./06-METHODOLOGY-AND-WORKFLOW.md) | SDD, TDD, BDD, EDD, ADRs, Vertical Slices, ciclo de vida de uma feature | Para decidir como trabalhar e seguir o fluxo |
| [07-BACKEND-ARCHITECTURE.md](./07-BACKEND-ARCHITECTURE.md) | Rust: camadas api/application/domain/infra, SOLID, guia de legibilidade, erros, testes | Ao escrever ou revisar código do backend |
| [08-FRONTEND-ARCHITECTURE.md](./08-FRONTEND-ARCHITECTURE.md) | React + Untitled UI, arquitetura baseada em features, guia de legibilidade, testes | Ao escrever ou revisar código do frontend |
| [09-ENVIRONMENT-AND-DOCKER.md](./09-ENVIRONMENT-AND-DOCKER.md) | WSL, Postgres no Docker, `.env`, comandos do dia a dia | Ao configurar o ambiente ou rodar o projeto |
| [10-PRACTICES.md](./10-PRACTICES.md) | Git, tamanho de PR, paginação, idempotência, template de PR, ADRs e fluxo | Em todo PR |
| [11-VISUAL-IDENTITY.md](./11-VISUAL-IDENTITY.md) | Paleta Sinal, tipografia, componentes e layout das telas públicas | Ao desenhar ou implementar qualquer tela |
| [adr/](./adr/) | Architecture Decision Records (ADR-0001: stack e arquitetura; ADR-0002: código em português; ADR-0004: banco e isolamento; ADR-0006: autenticação e sessão; ADR-0009: identidade visual; ADR-0003: criptografia BYOK; ADR-0010: provedores de LLM; ADR-0005: progresso da geração; ADR-0007: evals; ADR-0011: geração estruturada) | Antes de mudar tecnologia, padrão ou estrutura |

## 3. Convenções de IDs

| Prefixo | Significado | Exemplo |
|---|---|---|
| `OBJ-xx` | Objetivo de produto | `OBJ-01` |
| `RF-xx` | Requisito funcional | `RF-03` |
| `CA-xx.y` | Critério de aceite do requisito RF-xx | `CA-03.2` |
| `RNF-xx` | Requisito não funcional | `RNF-04` |
| `QG-xx` | Quality Gate | `QG-02` |
| `ADR-xxxx` | Architecture Decision Record | `ADR-0001` |
| `EVAL-xx` | Avaliação de saída de IA | `EVAL-01` |

## 4. Como usar no fluxo SDD

### 4.1 Preparar o repositório

1. Copie esta pasta para o repositório em `/docs/specs/`.
2. Crie `/docs/adr/` para os ADRs e `/evals/` para os datasets de avaliação de IA.
3. Adicione um arquivo de instruções para o agente na raiz, por exemplo `CLAUDE.md` (Claude Code) ou `.cursor/rules/specs.mdc` (Cursor), apontando para as specs:

~~~markdown
## Regras de desenvolvimento
- Antes de implementar qualquer feature, leia /docs/specs/00-INDEX.md e o arquivo de spec correspondente.
- A spec é a fonte da verdade. Se o código precisar divergir, atualize a spec PRIMEIRO e registre a mudança.
- Toda implementação deve citar os IDs (RF-xx, RNF-xx, CA-xx) no PR.
- Não implemente nada listado como "Fora de escopo" em 01-VISION-AND-SCOPE.md.
- Siga os Quality Gates de /docs/specs/05-QUALITY-GATES.md.
- Módulos críticos (criptografia BYOK, parser/validador de resposta de LLM, regras de progresso e validação de skills) são desenvolvidos com TDD.
~~~

### 4.2 Ciclo por feature (resumo)

1. **Especificar:** escolher ou refinar o `RF-xx` em `02-FUNCTIONAL-SPECS.md`, com critérios de aceite e cenários BDD.
2. **Revisar a spec:** checar coerência com escopo, RNFs e modelo de dados.
3. **Planejar:** pedir ao agente um plano de implementação que cite os IDs da spec (sem código ainda).
4. **Testes primeiro:** transformar os cenários Gherkin em testes BDD e escrever testes unitários (TDD) para a regra de negócio.
5. **Implementar:** menor fatia vertical que faça os testes passarem.
6. **Quality Gates:** rodar os gates locais, de CI, de conformidade com a spec e de saída de IA.
7. **Merge e atualização da spec:** marcar status dos requisitos e registrar decisões em ADRs.

O passo a passo detalhado está em [06-METHODOLOGY-AND-WORKFLOW.md](./06-METHODOLOGY-AND-WORKFLOW.md).

### 4.3 Prompts úteis para o agente

**Planejar uma feature**
~~~text
Leia /docs/specs/02-FUNCTIONAL-SPECS.md (RF-03) e /docs/specs/03-NON-FUNCTIONAL-AND-SECURITY.md.
Gere um plano de implementação em fatias verticais, listando para cada passo os IDs RF/CA/RNF atendidos,
os testes BDD/TDD a escrever e os arquivos do modelo de dados afetados. Não escreva código ainda.
~~~

**Gerar testes a partir do BDD**
~~~text
Converta os cenários Gherkin do RF-05 em testes automatizados (features + steps ou testes de integração equivalentes).
Cada teste deve ter no nome o ID do cenário. Não implemente a feature ainda; os testes devem falhar.
~~~

**Auditar conformidade com a spec**
~~~text
Compare o diff atual com /docs/specs/. Liste: requisitos atendidos, critérios de aceite sem teste,
divergências entre código e spec e qualquer funcionalidade fora de escopo. Responda no formato do checklist QG-03.
~~~

## 5. Ordem sugerida de implementação do MVP

| Ordem | Fatia | Requisitos |
|---|---|---|
| 1 | Conta, autenticação e LGPD | RF-01, RF-11 |
| 2 | Configuração BYOK e teste de chave | RF-02, RNF-01 a RNF-05 |
| 3 | Geração de roadmap e aceite por fase | RF-03, RF-04 |
| 4 | Notas diárias e detecção de bloqueios | RF-05, RF-06 |
| 5 | Checklist de skills e validação por evidência | RF-07, RF-08 |
| 6 | Entrevista simulada e feedback | RF-09 |
| 7 | Resumo de portfólio por fase | RF-10 |
| 8 | Painel e primeiros passos | RF-12 |
