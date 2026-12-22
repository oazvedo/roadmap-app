# ADR-0010 — Provedores de LLM: abstração, cliente HTTP e URL base

- Status: Aceita
- Data: 2026-12-19
- Requisitos relacionados: RF-02, RNF-12, RNF-14, RNF-03 ([plano RF-02](../plans/RF-02.md))

## Contexto

O RNF-12 pede uma interface agnóstica de provedor. O RF-02 só precisa testar a chave, mas o RF-03 em diante vai gerar texto e saídas estruturadas pela mesma interface. O provedor `openai_compatible` recebe uma URL informada pela pessoa, o que abre a porta para SSRF (a API fazer requisições a endereços internos).

## Opções consideradas

**Interface:** definir já `testar_chave`, `gerar_estruturado` e `transmitir_texto`, ou só `testar_chave` agora.

**URL base de `openai_compatible`:** aceitar qualquer `https`, ou validar o destino.

## Decisão

- **Porta na `application`, adapters na `infra`.** Agora só o teste de chave (`TestadorChaveLlm::testar`; `ProvedorLlm` é o enum do domínio); `gerar_estruturado` e `transmitir_texto` entram com o RF-03, quando houver um chamador (sem código sem uso). Os casos de uso nunca conhecem códigos de erro de provedor: os adapters normalizam para `ErroLlm` (`invalid_key`, `rate_limited`, `quota_exceeded`, `timeout`, `provider_unavailable`), os códigos do RNF-14.
- **Cliente HTTP `reqwest` com `rustls`**, timeout total de 10 s no teste de chave, sem seguir redirecionamentos.
- **Teste de chave sem custo:** `GET /v1/models` nos quatro provedores (Anthropic com `x-api-key` e `anthropic-version`; os demais com `Authorization: Bearer`). Não gera tokens e não depende de modelo.
- **Mapeamento:** 401 → `invalid_key`; 403 → `invalid_key` no teste da chave e `request_refused` na geração, porque ali o provedor também usa 403 para recusar o conteúdo; é `invalid_key` também o 400 com "Incorrect API key", que é como a xAI recusa a chave; 429 → `rate_limited`, salvo corpo que indique cota ou crédito esgotado (402, ou 429 com `insufficient_quota`/`credit`) → `quota_exceeded`; 400 que fale em cota, crédito ou cobrança → `quota_exceeded`; 5xx e respostas não reconhecidas → `provider_unavailable`; estouro de tempo → `timeout`.
- **URLs fixas** para Anthropic, OpenAI e xAI. Só `openai_compatible` usa a URL da pessoa, e ela passa por validação antes de qualquer requisição: apenas `https`, sem credenciais na URL, e o nome é resolvido por um resolvedor próprio que **recusa endereços de loopback, privados, link-local e não roteáveis**. A conexão usa o IP já validado, o que evita DNS rebinding.
- **Consequência para modelos locais:** servidor local em `http://localhost` não é aceito no MVP (o modelo de dados já exige `https`); a pessoa precisa de um gateway público com TLS.
- **Gemini (acrescentado em 2026-12-22):** provedor próprio (`gemini`), com URL fixa, usando a [API compatível com a OpenAI](https://ai.google.dev/gemini-api/docs/openai?hl=pt-BR) do Google. Assim a pessoa não precisa conhecer a URL base, e a tela pode avisar sobre o plano gratuito. O modelo padrão deve estar no [plano gratuito](https://ai.google.dev/gemini-api/docs/pricing) e passar no EVAL-01 antes do merge do adapter. O mapeamento de erros e o formato da chave são conferidos nesse PR.
- **Termos do Gemini:** os [termos da API](https://ai.google.dev/gemini-api/terms) exigem 18 anos ou mais, vetam o uso em apps com acesso provável de menores, permitem que revisores humanos leiam o que passa pelo plano gratuito e pedem para não enviar dados pessoais nele. Para oferecer um app a pessoas do Espaço Econômico Europeu, da Suíça e do Reino Unido, só vale o plano pago. Por isso o app é só para maiores de 18 anos, com confirmação no cadastro (RF-01, decisão do André em 2026-12-22). **Em aberto:** como tratar pessoas dessas regiões. O adapter não entra antes dessa decisão.
- **Mensagens de erro do provedor nunca são repassadas** nem logadas: só o código normalizado.

## Consequências

**Positivas**
- Cada provedor novo é um adapter, sem tocar nos casos de uso.
- O teste de chave não gasta créditos.
- A URL livre não permite sondar a rede interna.

**Negativas**
- Quem usa modelo local sem TLS não consegue no MVP.
- O endpoint de teste faz chamadas externas a pedido da pessoa; sem rate limiting geral (RNF-16, previsto para o deploy), ele pode ser usado para gerar tráfego. Mitigado pela exigência de sessão e pela validação de destino.
