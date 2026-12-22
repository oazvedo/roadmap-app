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
- **Modelo e esforço da Anthropic:** o Claude Sonnet 5.5 raciocina por padrão, com esforço `high`, e o raciocínio conta no tempo e no limite de tokens. O adapter informa `output_config.effort` quando usa o modelo padrão; com um modelo informado pela pessoa, não envia o campo, porque nem todos o aceitam. O EVAL-01 compara `claude-sonnet-5-5` e `claude-sonnet-5-6` em `low` e `medium`, e o relatório decide o padrão.
- **Fim da resposta:** só vale a resposta que o provedor diz ter terminado normalmente (`end_turn` na Anthropic, `stop` nos demais). Corte, recusa e `schema_enforcement_failed` contam como `invalid_output`.
- **Tentativas:** 45 s por tentativa; até 2 repetições com espera para `rate_limited` e `provider_unavailable`; 1 para `timeout`; 1 com correção para saída inválida. O total da requisição é limitado a 2 minutos.

## Consequências

- Os casos de uso continuam sem conhecer provedores.
- Uma geração pode cobrar mais de uma chamada da chave da pessoa; todas ficam no registro de uso.
