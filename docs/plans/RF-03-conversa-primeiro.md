# Plano — Conversa primeiro, chave no fim

- Status: Proposto
- Data: 2026-12-22
- Spec: [RF-03](../02-FUNCTIONAL-SPECS.md) (chave no fim, respostas guardadas; CA-03.13 a CA-03.15), RF-02, [11 §7.4](../11-VISUAL-IDENTITY.md#74-conversa-de-roadmap-rf-03)
- ADRs: nenhum novo

## Objetivo

A conversa abre sem chave de IA. A chave só é pedida na hora de gerar, e as respostas ficam guardadas no navegador. Só frontend: a API já recusa a geração sem chave (`ai_not_configured`) sem chamar o LLM.

## Respostas guardadas

- `localStorage`, uma entrada por conta (id do usuário): etapa, cargo atual, cargo-alvo, detalhes e a data da última mudança.
- A conversa volta de onde parou. Uma geração em andamento não é retomada: volta para o passo anterior a ela.
- Apagadas quando o roadmap é criado, quando a pessoa sai da conta e 7 dias depois da última mudança. Sessão que expira não apaga.
- Entrada ilegível ou de formato antigo é descartada. Sem `localStorage` disponível, a conversa funciona sem guardar.
- A chave de IA nunca é guardada.

O módulo fica em `compartilhado/`, porque a conversa (roadmaps) grava e o sair (autenticação) apaga.

## Chave no fim

- Sai o convite "Configure sua chave" que hoje substitui a conversa.
- Ao pedir a geração sem chave, ou com chave inválida, a IA responde "Já tenho o que preciso. Para montar as fases, falta a sua chave de IA.", com "Conectar a chave de IA" e "Mudar as respostas".
- "Conectar a chave de IA" abre o formulário da chave como passo seguinte, na própria `/roadmap/novo`, reusando o da tela Chave de IA, com "Voltar".
- Salva a chave, aparece "Montar o roadmap", que gera com as respostas dadas. Nada começa sozinho.
- Se a consulta da chave falhar, a geração segue e a API decide.
- Quem já tem chave válida não vê diferença.

## PRs

| PR | Conteúdo |
|---|---|
| 1 `feat/rf03-guardar-respostas` | armazenamento, restauração, limpeza ao criar e ao sair |
| 2 `feat/rf03-chave-no-fim` | balão da chave, passo do formulário, "Montar o roadmap" |

Cada PR: até 500 linhas; `lint`, `format:check`, `typecheck`, `test` e `build`; conferência no navegador em tela larga e estreita. Em sequência, sem subagentes: os dois mexem na mesma conversa.

## Testes

- Armazenamento: separa contas, expira em 7 dias, descarta entrada ilegível, funciona sem `localStorage`.
- Conversa: volta de onde parou (CA-03.15); apaga ao criar e ao sair.
- Sem chave: responde tudo, a chave é pedida só ao gerar, nenhum `POST /roadmaps` (CA-03.13).
- Depois de salvar a chave, "Montar o roadmap" envia as respostas anteriores (CA-03.14).

## Fora

- Vaga, atalhos de estudante e respostas vindas do perfil (RF-03 e RF-18).
- Indicador "Passo N de 4" e o painel sem chave (RF-12, etapa 9).
- Gemini e os textos do plano gratuito na tela da chave (RF-02).
