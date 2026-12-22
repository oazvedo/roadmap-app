# ADR-0012 — Identidade visual: Rampa e paleta Azul-tinta e céu

- Status: Aceita
- Data: 2026-12-21
- Requisitos relacionados: RNF-17 (acessibilidade); telas de RF-01 a RF-12
- Substitui: [ADR-0009](./0009-identidade-visual-sinal.md)

## Contexto

A identidade Sinal (papel claro, laranja, rótulos `//` em mono e janela de terminal) ficou parecida com a de outras ferramentas de IA para código. O André pediu uma proposta com personalidade própria, focada em estudo, para estudantes e devs.

## Opções consideradas

1. Manter a Sinal.
2. "Caderno": metáfora de caderno de estudo, com folha pautada e marca-texto. Recusada por parecer infantil.
3. "Versão adulta" do Caderno: verde garrafa, linhas finas e cantos retos. Recusada por ser quadrada e sem personalidade.
4. "Rampa": a carreira como uma linha que sobe em degraus curvos, botões em cápsula e cartões arredondados.

Para a Rampa foram comparadas cinco paletas: verde e lilás, petróleo e damasco, azul-tinta e céu, vinho e rosa, grafite e água.

## Decisão

Opção 4, com a paleta **Azul-tinta e céu**, escolhidas pelo André. A especificação está em [11 — Identidade Visual](../11-VISUAL-IDENTITY.md):

- Linha contínua é o que a pessoa aceitou; pontilhada é proposta da IA.
- Cores como tokens por função, para permitir outras paletas.
- Tipografia da família Red Hat: Display, Text e Mono (só para código).
- Só tema claro no MVP. Os componentes continuam sendo os do Untitled UI; muda o tema.

## Consequências

**Positivas**
- A diferença entre proposta e aceite, regra central do produto, fica visível em todas as telas.
- Contraste medido para os pares de cor de texto, botão e contorno (RNF-17).
- Deixar o usuário escolher a paleta fica possível sem redesenhar componentes. É uma ideia em aberto, sem requisito nem prazo.

**Negativas / riscos**
- As telas já implementadas usam a Sinal até um plano próprio trocar tema e fontes.
- A linha em degraus é um desenho próprio (SVG): precisa de texto alternativo e de versão para telas estreitas.
- Os estados vazios de Diário, Bloqueios, Skills, Entrevistas e Portfólio ainda não foram desenhados na Rampa; seguem as regras do doc 11. O Painel desenhado também não mostra Constância, skills da fase e última entrevista, que o RF-12 pede.
