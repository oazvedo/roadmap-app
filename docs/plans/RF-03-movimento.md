# Plano — Progresso da geração e transições

- Status: Proposto
- Data: 2026-12-22
- Spec: [11 §7.4 e §11](../11-VISUAL-IDENTITY.md#11-movimento-e-transições), RF-03, issue 107
- ADRs: [ADR-0005](../adr/0005-progresso-da-geracao.md); nenhum novo

## Objetivo

O progresso da geração passa a ser contínuo, e as telas que já existem ganham os movimentos do §11. Só frontend: sem mudança em banco ou API.

## Progresso da geração

- O percentual é calculado pelo tempo decorrido: cada uma das 5 etapas vale 20 pontos em 7 s, e a última para em 95 até a resposta chegar.
- Círculo de 76 px com borda de 7 px (SVG), algarismos de largura fixa.
- A etapa atual tem um anel de 22 px que se enche; ao terminar, o círculo se preenche e o check é desenhado em 260 ms.
- Depois de 35 s o percentual fica em 95. Para a tela não parecer travada, o anel da última etapa passa a girar e o tempo decorrido continua subindo (o ADR-0005 pede o tempo decorrido, que hoje não aparece).
- Quando a resposta chega, o progresso vai a 100% e o resumo aparece 400 ms depois.
- Leitor de tela anuncia só a troca de etapa. Com movimento reduzido, o percentual muda de 20 em 20, sem animação.
- Cancelar funciona a qualquer momento.

## Transições

Só CSS, sem biblioteca nova. Curvas e durações viram variáveis do tema.

| Movimento do §11 | Onde se aplica hoje |
|---|---|
| Trocar de tela pelo menu | conteúdo do `LayoutApp` |
| Avançar ou voltar num fluxo | roadmap, conversa e chave de IA; entrar e criar conta |
| Entrar no app ou sair | troca entre o layout público e o do app |
| Bloco que abre no lugar | edição de fase, pedido de outra versão, confirmações, detalhes da conversa |
| Erro ou texto que troca | mensagens de erro |
| Conversa | balões |
| Fase concluída e mudanças de cor | cartões e tarefas da trilha |

- Abrir pelo endereço ou recarregar não anima.
- Ação feita pelo teclado troca na hora (menos a conversa).
- Movimento reduzido: só opacidade, até 240 ms.

Ficam de fora as linhas do §11 sem tela hoje: janela, menu "Mais", painel de notificações e tour. Entram com a etapa de cada uma.

## PRs

| PR | O que entra |
|---|---|
| 1 `feat/rf03-progresso` | círculo, anel das etapas, check, 95% e 100% |
| 2 `feat/rf13-transicoes-telas` | menu, fluxos, entrada e saída, regra do teclado |
| 3 `feat/rf13-transicoes-blocos` | blocos, erros, conversa, fase concluída e cores |

Cada PR tem até 500 linhas e passa por `lint`, `format:check`, `typecheck`, `test`, `build` e conferência no navegador, em tela larga e estreita.

## Testes

- Percentual por tempo (com relógio falso): sobe de 1 em 1, para em 95, vai a 100 com a resposta.
- Movimento reduzido: valores de 20 em 20.
- O anúncio do leitor de tela muda só na troca de etapa.
- Cancelar no meio não deixa temporizador rodando.
- Primeira carga e navegação por teclado não recebem classe de animação.
