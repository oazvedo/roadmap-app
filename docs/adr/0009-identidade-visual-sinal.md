# ADR-0009 — Identidade visual: paleta Sinal e layout hero

- Status: Substituída pela [ADR-0012](./0012-identidade-visual-rampa.md)
- Data: 2026-12-17
- Requisitos relacionados: RF-01, RNF-17 (acessibilidade)

## Contexto

O frontend usava o tema padrão do Untitled UI (roxo `#7F56D9`). O protótipo do RF-01 comparou o layout original (duas metades), três layouts alternativos (bento, hero com cartão e cartão central) e oito paletas: quatro de referência (Balanço, Vektor, Norte e Anzol) e quatro voltadas para tecnologia (Terminal, Elétrico, Violeta e Sinal). O público do app é de profissionais de tecnologia, e o visual padrão não comunicava isso.

## Opções consideradas

1. Manter o tema padrão do Untitled UI.
2. Paleta escura de tecnologia (Terminal, Elétrico ou Violeta).
3. Paleta clara Sinal (papel técnico, tinta carbono e laranja de destaque) com layout hero nas telas públicas.

## Decisão

Opção 3, escolhida pelo André. A especificação completa está em [11 — Identidade Visual](../11-VISUAL-IDENTITY.md):

- Paleta 60/30/10: `#F7F7F5`, `#111111` e `#FF5A1F`.
- Tipografia: Space Grotesk (títulos), Inter (texto) e JetBrains Mono (rótulos técnicos).
- Login e cadastro no layout hero com cartão.
- Só tema claro no MVP.
- Os componentes continuam sendo os do Untitled UI; muda o tema.

## Consequências

**Positivas**
- O visual comunica "ferramenta para quem trabalha com tecnologia" desde a primeira tela.
- Uma só cor de destaque deixa claro qual é a ação principal de cada tela.
- Contraste conferido para todos os pares de cor (RNF-17).

**Negativas / riscos**
- O tema do Untitled UI precisa ser ajustado (escala de cores, fontes), e componentes novos vindos da CLI chegam com o roxo até o tema ser trocado.
- O laranja não serve como cor de texto; usar o tom `#C2410C` exige atenção na revisão.
- Três famílias de fonte aumentam o peso da página; carregar só os pesos usados.
