# Plano — Menu no computador e barra inferior no celular

- Status: Proposto
- Data: 2026-12-22
- Spec: [RF-13](../02-FUNCTIONAL-SPECS.md#rf-13--navegação-e-menu-lateral), [11 §7.1 e §11](../11-VISUAL-IDENTITY.md#71-estrutura)
- ADRs: nenhum novo

## Objetivo

O menu ganha a estrutura do RF-13 no computador e vira uma barra inferior abaixo de 960 px. Só frontend.

## Itens

Um item só entra quando a tela dele existe (RF-13). Hoje:

| Grupo | Computador | Celular |
|---|---|---|
| Principal | Início, Roadmap | Início, Roadmap |
| Conta, no pé | Chave de IA, Sair | dentro de "Mais" |

- "Início" vira "Painel" com a tela do painel (etapa 9). "Chave de IA" vira "Configurações" com as abas (etapa 10).
- Cada etapa seguinte acrescenta o próprio item. A barra já fica pronta para Diário e Skills, e "Mais" para Bloqueios, Entrevistas e Portfólio.
- Notificações, sino e contador de bloqueios vêm com as telas deles.

## Computador

- Lateral de 236 px como hoje, com o e-mail da conta no fim.
- Link "Pular para o conteúdo" antes do menu.
- A lista de itens passa a ser um dado só, usado pelo menu e pela barra.

## Celular (abaixo de 960 px)

- Barra inferior fixa: itens principais e "Mais". A aba atual tem fundo Azul-tinta, ícone branco e `aria-current="page"`; áreas de 44 px; respeita a área segura do aparelho.
- "Mais" abre uma folha que sobe da borda de baixo (480 ms; desce em 320 ms), com foco preso, Esc e toque fora fechando. Usa o modal do `react-aria-components`, que já é dependência.
- Quando a tela atual está dentro de "Mais", é ele que fica destacado.
- No topo fica só o logo.
- A barra some na conversa de geração (`/roadmap/novo`), que ganha um botão "Voltar".
- Pelo teclado a folha abre sem animação; com movimento reduzido, só opacidade.
- Toasts e o campo de resposta não ficam atrás da barra.

## PRs

| PR | Conteúdo |
|---|---|
| 1 `feat/rf13-menu-computador` | itens como dado, grupos, e-mail, pular para o conteúdo |
| 2 `feat/rf13-barra-inferior` | barra, folha "Mais", conversa sem barra, movimento |

Cada PR: até 500 linhas; `lint`, `format:check`, `typecheck`, `test` e `build`; conferência no navegador em tela larga e estreita. Em sequência, sem subagentes: os dois mexem no mesmo menu.

## Testes

- Só o item atual com `aria-current` (CA-13.2); nas telas dentro de "Mais", ele destacado.
- Sair continua funcionando nos dois formatos (CA-13.6).
- "Mais": abre, fecha com Esc e devolve o foco.
- Sem barra em `/roadmap/novo` (CA-13.1).

## Fora

- Telas novas e os itens delas.
- Contador de bloqueios (CA-13.3, CA-13.4, CA-13.7), notificações e sino.
- Abas de Configurações (CA-13.9).
- Barra escondida na entrevista, que vem com a etapa 7.
