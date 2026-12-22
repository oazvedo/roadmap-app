# ADR-0011 — Geração estruturada: porta, modelos padrão e tentativas

- Status: Aceita
- Data: 2026-12-20 (revisada em 2026-12-21)
- Requisitos relacionados: RNF-12 a RNF-15, RF-03 ([plano RF-03](../plans/RF-03.md))

## Contexto

O [ADR-0010](./0010-provedores-llm.md) deixou a geração para o RF-03. Falta definir a porta, o modelo usado quando a pessoa não informa um e quem faz as novas tentativas.

## Decisão

- **Porta `GeradorLlm::gerar_estruturado`** (instruções, mensagem, schema, limite de tokens) devolve texto e contagem de tokens. Cada adapter usa a saída estruturada do provedor, conferida na documentação oficial no PR do adapter.
- **Validação na `application`:** extrair JSON, validar o formato e as regras de negócio (RNF-13), igual para todos os provedores.
- **Modelo:** o da configuração; sem ele, um padrão por provedor, definido num só lugar e conferido na documentação no PR dos adapters (Anthropic: `claude-sonnet-5-5`). Em `openai_compatible` não há padrão: a geração exige o modelo e responde `400` com o pedido para informá-lo.
- **Esforço de raciocínio:** o Claude Sonnet 5.5 e o Grok 4.7 raciocinam por padrão em `high`, o que pesa no tempo e no custo. O adapter informa o esforço quando usa o modelo padrão (`output_config.effort` na Anthropic, `reasoning_effort` na xAI); com um modelo informado pela pessoa, não envia o campo, porque nem todos o aceitam. Padrões: `grok-4.7` em `low`, aprovado no EVAL-01, e `claude-sonnet-5-5` em `medium`, ainda sem eval.
- **Fim da resposta:** só vale a resposta que o provedor diz ter terminado normalmente (`end_turn` na Anthropic, `stop` nos demais). Corte, recusa e `schema_enforcement_failed` contam como `invalid_output`.
- **Tentativas:** 120 s por tentativa; até 2 repetições com espera para `rate_limited` e `provider_unavailable`; 1 com correção para saída inválida; nenhuma para `timeout`, porque repetir cobra de novo e costuma estourar outra vez. O total da requisição é limitado a 4 minutos. O prazo inicial de 45 s cortou 9 dos 15 casos na primeira execução do EVAL-01; com 120 s e o prompt v2, os 15 passaram.

## Consequências

- Os casos de uso continuam sem conhecer provedores.
- Uma geração pode cobrar mais de uma chamada da chave da pessoa; todas ficam no registro de uso.
