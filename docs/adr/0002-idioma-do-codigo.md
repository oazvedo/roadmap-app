# ADR-0002 — Código em português

- Status: Aceita
- Data: 2026-12-17
- Requisitos relacionados: RNF-20 (manutenibilidade)

## Contexto

O código precisa ser legível para devs júnior/pleno em início de carreira, e os termos do produto (roadmap, fase, tarefa, nota, bloqueio, evidência) já estão definidos em português nas specs. Misturar nomes em inglês no código com specs em português obriga a traduzir mentalmente a cada leitura.

## Opções consideradas

1. Código todo em inglês, interface em pt-BR.
2. Código em português, mantendo em inglês só o que vem de fora (linguagem, bibliotecas, contratos externos).

## Decisão

Opção 2. O padrão do projeto é escrever o código em **português**:

- **Em português:** tipos (structs, enums, traits, componentes), variantes de enum, funções, métodos, variáveis, constantes, campos, módulos, arquivos, pastas e testes.
- **Sem acentos nem `ç`** em identificadores e nomes de arquivo (`configuracao`, `CartaoFase`).
- **Continuam em inglês:** palavras-chave da linguagem; APIs e tipos das bibliotecas (`Result`, `impl From`, `useState`, `onClick`); o construtor idiomático `new` do Rust; o prefixo `use` dos hooks do React; os nomes dos crates de camada (`api`, `application`, `domain`, `infra`); a pasta `components/` gerada pelo Untitled UI; siglas e termos técnicos consagrados (`id`, `api`, `llm`, `byok`, `dto`, `handler`); prefixos do Conventional Commits.
- **Contratos externos continuam como especificados:** nomes de tabelas, colunas e valores gravados no banco ([04](../04-DATA-MODEL.md)), campos do JSON e parâmetros da API, cabeçalhos HTTP e códigos de erro (RNF-14). A conversão acontece na `infra` (banco) e na `api` (JSON).

Convenções detalhadas: backend em [07 §6.2](../07-BACKEND-ARCHITECTURE.md#62-nomes-em-português), frontend em [08 §5.1](../08-FRONTEND-ARCHITECTURE.md#51-nomes-em-português).

## Consequências

**Positivas**
- Código e specs usam as mesmas palavras; fica mais fácil achar no código o que um RF descreve.
- Leitura mais natural para o público-alvo do projeto.

**Negativas / riscos**
- Mistura inevitável com nomes em inglês das bibliotecas (`impl From<ErroRepositorio> for ErroAplicacao`).
- Exemplos e respostas da comunidade estão em inglês; exige atenção para traduzir nomes ao copiar.
- Agentes de código tendem a gerar nomes em inglês; a revisão (QG-03) precisa conferir.
