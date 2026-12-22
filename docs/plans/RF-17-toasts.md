# Plano RF-17 — Toasts

- Status: Proposto (2026-12-22)
- Spec: [RF-17](../02-FUNCTIONAL-SPECS.md#rf-17--notificações-e-toasts), [11 §10](../11-VISUAL-IDENTITY.md#10-notificações-e-toasts)
- Objetivo: login, cadastro, logout, roadmap criado e chave de IA salva ou removida respondem com um toast, em um PR só.
- Critérios: CA-17.1 (só a coluna Toast desses eventos), CA-17.3 (na remoção da chave) e CA-17.8.
- Desenho: `compartilhado/toasts` guarda a fila fora do React, para os hooks chamarem `mostrarToast` sem provedor, e `rotas.tsx` mostra a `RegiaoToasts` em todas as telas. Sem mudança na API nem no banco.
- Fora do escopo: central de notificações, e-mails e preferências (plano próprio); toasts de notas, skills, fases, portfólio e exportação, que entram com a tela de cada um, junto do tipo "em andamento" e do "Desfazer".
