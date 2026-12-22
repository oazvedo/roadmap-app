# Plano — Identidade Rampa no frontend

- Status: Aceito
- Data: 2026-12-22
- Spec: [11 — Identidade Visual](../11-VISUAL-IDENTITY.md), RNF-17
- ADR: [ADR-0012](../adr/0012-identidade-visual-rampa.md)

## Objetivo

As telas que já existem deixam a identidade Sinal e passam a seguir a Rampa. As telas do RF-03 já nascem nela ([plano RF-03](./RF-03.md), PR 7).

## Fora do escopo

- Botões do Google e do GitHub, "Esqueci a senha" e a tela "Conta criada": entram com o RF-14 e o RF-15, junto do backend.
- Itens do menu de telas que ainda não existem: cada um entra com a sua tela.
- Tema escuro e escolha de paleta (ADR-0012).

## Critérios de aceite

| ID | Critério |
|---|---|
| CA-RAMPA.1 | Cores, fontes, botões e campos seguem o doc 11 §2, §3 e §5, por tokens do tema |
| CA-RAMPA.2 | Login, cadastro e Política de Privacidade seguem o §6, inclusive abaixo de 960 px |
| CA-RAMPA.3 | A área logada tem o menu lateral do §7.1, com o item da tela atual marcado |
| CA-RAMPA.4 | A tela Chave de IA segue o §7.5, com a chave salva na faixa Noite |
| CA-RAMPA.5 | O app fica claro mesmo com o sistema no modo escuro |

## PRs

| PR | Conteúdo | Critérios |
|---|---|---|
| 1 `feat/identidade-rampa` | Tema, fontes, componentes base e telas públicas | CA-RAMPA.1, .2 e .5 |
| 2 `feat/rampa-area-logada` | Menu lateral, Chave de IA, convite e página inicial | CA-RAMPA.3 e .4 |
