# 01 — Visão e Escopo

## 1. Visão do produto

**Career Roadmap AI** é um app **web-first** de progressão de carreira pessoal. O usuário informa o cargo-alvo (ex.: Tech Lead), o nível atual e o contexto profissional. A IA gera um **roadmap** dividido em **fases** e **tarefas**. Depois disso, o app acompanha o progresso por meio de notas diárias, checklist de skills, entrevistas simuladas e resumos de portfólio.

O produto usa **BYOK (Bring Your Own Key)**: cada usuário configura a própria chave de API de um provedor de LLM (Anthropic Claude, OpenAI/GPT, xAI/Grok, Google/Gemini, ou qualquer endpoint compatível com a API da OpenAI). As chamadas de IA são cobradas direto na conta do usuário com o provedor, e o **custo de API para o dono do app é zero**.

### Declaração de visão

> Para estudantes e profissionais de tecnologia que querem evoluir de carreira com direção clara, o Career Roadmap AI é um mentor pessoal com IA que transforma um cargo-alvo em um plano executável, acompanha o progresso diário, aponta onde a pessoa está travada e prepara para entrevistas. Diferente de listas genéricas de estudo, ele é personalizado, revisável pelo usuário e pago com a chave de IA do próprio usuário.

## 2. Objetivos

| ID | Objetivo | Como medir |
|---|---|---|
| OBJ-01 | Gerar roadmaps úteis e personalizados para um cargo-alvo | ≥ 70% dos roadmaps gerados são aceitos com pouca ou nenhuma edição (métrica de produto; coletar só com consentimento) |
| OBJ-02 | Custo zero de LLM para o dono do app | 100% das chamadas de LLM usam chave BYOK do usuário |
| OBJ-03 | Acompanhar progresso e detectar bloqueios | Usuário recebe sinalização de bloqueio baseada nas notas |
| OBJ-04 | Validar aprendizado com evidências reais | Skills podem ser comprovadas por link de curso/projeto analisado pela IA |
| OBJ-05 | Preparar o usuário para entrevistas do cargo-alvo | Feedback estruturado por pergunta e por sessão |
| OBJ-06 | Transformar progresso em portfólio público | Resumo gerado ao fim de cada fase |

## 3. Personas

| Persona | Descrição | Necessidade principal |
|---|---|---|
| Dev pleno querendo virar Tech Lead | 3 a 6 anos de experiência, forte tecnicamente, pouca exposição a liderança | Roadmap com liderança, arquitetura, comunicação e gestão de pessoas |
| Dev júnior/pleno em transição de stack | Quer migrar de área ou tecnologia | Plano faseado com projetos práticos |
| Profissional preparando entrevistas | Está aplicando para vagas | Treino de entrevista com feedback de hiring manager |
| Estudante buscando estágio ou primeiro emprego | Tem 18 anos ou mais, estuda tecnologia, ainda não trabalhou na área e pode não ter como pagar por uma chave de IA | Plano que parte dos fundamentos, vira portfólio e prepara para a seleção |

## 4. Escopo do MVP (dentro do escopo)

| # | Capacidade | Requisito |
|---|---|---|
| 0 | Cadastro, login (senha, Google e GitHub), recuperação de senha e gestão de conta | RF-01, RF-11, RF-14, RF-15 |
| 1 | **Configuração BYOK de LLM**: multiprovedor, aberto/agnóstico, com teste de chave | RF-02 |
| 2 | **Gerador de roadmap por IA** a partir do cargo-alvo, dividido em fases e tarefas, com **revisão/aceite do usuário por fase**; pode partir do texto de uma vaga | RF-03, RF-04 |
| 3 | **Notas diárias / diário de progresso** vinculadas a tarefas do roadmap; a IA cruza notas e tarefas para mostrar **onde o usuário está travado/bloqueado** | RF-05, RF-06 |
| 4 | **Checklist de skills por fase**: a IA marca skills dominadas x faltantes; o usuário pode colar link de curso ou projeto para **validação por evidência** | RF-07, RF-08 |
| 5 | **Modo entrevista simulada**: a IA faz perguntas técnicas do cargo-alvo e dá **feedback no estilo hiring manager** | RF-09 |
| 6 | **Gerador de resumo de portfólio** ao fim de cada fase (post de LinkedIn / resumo de README do GitHub do que foi construído) | RF-10 |
| 7 | **Painel inicial**: primeiros passos para conta nova e resumo do que fazer agora, sem chamar a IA | RF-12 |
| 8 | **Menu lateral**: acesso a todas as telas da área logada, com a contagem de bloqueios abertos | RF-13 |
| 9 | **Tour guiado** no primeiro acesso e nos estados vazios | RF-16 |
| 10 | **Notificações e toasts**, com preferências por grupo no app e no e-mail | RF-17 |
| 11 | **Perfil**: nome, idioma dos textos da IA, cargo, experiência, horas e stack, usados para começar o próximo roadmap | RF-18 |
| 12 | **Exclusão de roadmap**, com confirmação do que será apagado; as notas do diário ficam | RF-19 |

## 5. Fora de escopo do MVP (V2 / Backlog)

| Item | Motivo | Versão alvo |
|---|---|---|
| **Funcionalidades de comunidade/sociais**: clube fechado de ~10 amigos, publicação de roadmaps para a comunidade, votação, comentários, seguir roadmaps e receber atualizações | Adiado por decisão do André na ligação; exige moderação, permissões e modelo social | V2 |
| **App desktop para Windows** (empacotamento Electron / Tauri) | MVP é web-first; desktop só depois de validar o produto | V2/V3 |
| Cobrar ou revender uso de LLM pelo app | Contraria o modelo BYOK | — |
| Notificação push do navegador | A central no app e o e-mail bastam no MVP | Backlog |
| App mobile nativo | Web responsivo é suficiente no MVP | Backlog |
| Integração automática com API do LinkedIn/GitHub para publicar | No MVP o resumo é gerado para copiar/colar | Backlog |
| Mentoria humana / marketplace de mentores | Fora da proposta | Backlog |
| Gamificação (ranking, badges, streaks públicos) | Não essencial para validar | Backlog |

> Regra: qualquer PR que implemente item desta tabela é **desvio de escopo** e deve ser bloqueado pelo QG-03, a menos que a spec seja alterada antes.

## 6. Premissas

- O usuário tem (ou consegue criar) uma chave de API de um provedor de LLM.
- O app é usado em navegador desktop e mobile (responsivo).
- O app é só para pessoas com 18 anos ou mais (RF-01).
- Interface em pt-BR no MVP; conteúdo gerado no idioma escolhido pelo usuário (padrão pt-BR).
- Stack técnica: backend Rust em camadas, frontend React + Untitled UI, PostgreSQL em Docker ([ADR-0001](./adr/0001-stack.md)). Novas decisões registradas em ADRs (ver 06).

## 7. Restrições

- A chave de API do usuário nunca pode ser exposta em texto puro após salva (RNF-01 a RNF-04).
- Dados de um usuário nunca podem ser acessados por outro (RNF-09).
- Toda saída estruturada de LLM deve ser validada contra schema (RNF-13).

## 8. Métricas de sucesso do MVP

| Métrica | Meta inicial |
|---|---|
| Usuários que configuram e validam a chave BYOK após cadastro | ≥ 60% |
| Roadmaps gerados que chegam a ter a 1ª fase aceita | ≥ 70% |
| Usuários ativos que registram ≥ 3 notas por semana | ≥ 40% |
| Falhas de geração por saída inválida do LLM (após 1 retry) | < 2% |
| Incidentes de vazamento de chave ou dados entre usuários | 0 |

## 9. Glossário

| Termo | Definição |
|---|---|
| BYOK | Bring Your Own Key: o usuário fornece a própria chave de API de LLM |
| Roadmap | Plano de evolução para um cargo-alvo |
| Fase | Etapa do roadmap com objetivo, duração estimada, tarefas e skills |
| Tarefa | Ação concreta dentro de uma fase (estudo, projeto, prática) |
| Nota diária | Registro livre de progresso, dúvidas ou dificuldades |
| Bloqueio | Tarefa/skill em que as notas indicam dificuldade recorrente ou falta de avanço |
| Evidência | Link de curso ou projeto usado para comprovar uma skill |
| Entrevista simulada | Sessão de perguntas e respostas conduzida pela IA |
| Resumo de portfólio | Texto gerado ao fim da fase para LinkedIn ou README do GitHub |
