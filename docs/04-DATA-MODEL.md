# 04 — Modelo de Dados

> Modelo lógico, independente de banco. Referência recomendada: PostgreSQL (tipos equivalentes em outros bancos são aceitáveis).
> Convenções: PK `id` UUID; todas as entidades de domínio têm `user_id` (direto ou via pai) para isolamento (RNF-09); timestamps em UTC (`timestamptz`).

## 1. Diagrama ER

~~~mermaid
erDiagram
    USER ||--o{ LLM_PROVIDER_CONFIG : "configura"
    USER ||--o{ ROADMAP : "possui"
    USER ||--o{ NOTE : "escreve"
    USER ||--o{ INTERVIEW_SESSION : "realiza"
    USER ||--o{ LLM_USAGE_LOG : "gera"
    USER ||--o{ NOTIFICATION : "recebe"
    USER ||--o{ NOTIFICATION_PREFERENCE : "escolhe"

    ROADMAP ||--|{ PHASE : "contém"
    PHASE ||--o{ TASK : "contém"
    PHASE ||--o{ SKILL : "contém"
    PHASE ||--o{ PORTFOLIO_SUMMARY : "gera"
    PHASE ||--o{ INTERVIEW_SESSION : "referencia"

    NOTE }o--o{ TASK : "vinculada a (NOTE_TASK)"
    NOTE }o--o{ SKILL : "menciona (NOTE_SKILL)"
    SKILL }o--o{ TASK : "avança com (SKILL_TASK)"

    SKILL ||--o{ SKILL_VALIDATION : "comprovada por"
    TASK ||--o{ BLOCKER : "pode ter"
    SKILL ||--o{ BLOCKER : "pode ter"

    INTERVIEW_SESSION ||--o{ INTERVIEW_MESSAGE : "contém"

    USER {
        uuid id PK
        varchar email UK
        varchar password_hash
        varchar display_name
        varchar locale
        timestamptz created_at
        timestamptz deleted_at
    }
    LLM_PROVIDER_CONFIG {
        uuid id PK
        uuid user_id FK
        varchar provider
        varchar model
        varchar base_url
        bytea api_key_ciphertext
        bytea api_key_iv
        bytea api_key_auth_tag
        bytea encrypted_dek
        int kek_version
        varchar masked_key
        varchar status
        boolean is_active
    }
    ROADMAP {
        uuid id PK
        uuid user_id FK
        varchar target_role
        varchar current_job_role
        varchar status
        varchar prompt_version
        timestamptz created_at
    }
    PHASE {
        uuid id PK
        uuid roadmap_id FK
        int order_index
        varchar title
        text objective
        jsonb topics
        varchar status
        int estimated_weeks
        timestamptz accepted_at
        date due_date
        timestamptz completed_at
    }
    TASK {
        uuid id PK
        uuid phase_id FK
        uuid topic_id
        int order_index
        varchar title
        varchar type
        varchar status
        boolean is_required
        varchar origin
        timestamptz completed_at
    }
    NOTE {
        uuid id PK
        uuid user_id FK
        uuid roadmap_id FK
        text content
        date note_date
        varchar mood
        timestamptz created_at
    }
    NOTE_TASK {
        uuid note_id FK
        uuid task_id FK
    }
    NOTE_SKILL {
        uuid note_id FK
        uuid skill_id FK
    }
    SKILL_TASK {
        uuid skill_id FK
        uuid task_id FK
    }
    SKILL {
        uuid id PK
        uuid phase_id FK
        varchar name
        varchar category
        varchar kind
        varchar status
        varchar status_source
        timestamptz evaluated_at
    }
    SKILL_VALIDATION {
        uuid id PK
        uuid skill_id FK
        uuid user_id FK
        text url
        varchar evidence_type
        varchar verdict
        numeric confidence
        text justification
        timestamptz created_at
    }
    BLOCKER {
        uuid id PK
        uuid user_id FK
        uuid roadmap_id FK
        uuid task_id FK
        uuid skill_id FK
        varchar severity
        varchar status
        text summary
        jsonb evidence_note_ids
        jsonb suggestions
        timestamptz detected_at
    }
    INTERVIEW_SESSION {
        uuid id PK
        uuid user_id FK
        uuid roadmap_id FK
        uuid phase_id FK
        varchar type
        varchar level
        int question_count
        varchar status
        numeric overall_score
        varchar recommendation
        jsonb final_feedback
    }
    INTERVIEW_MESSAGE {
        uuid id PK
        uuid session_id FK
        int sequence
        varchar role
        varchar kind
        text content
        jsonb feedback
    }
    PORTFOLIO_SUMMARY {
        uuid id PK
        uuid phase_id FK
        uuid user_id FK
        varchar format
        varchar tone
        text content
        text edited_content
        varchar prompt_version
    }
    LLM_USAGE_LOG {
        uuid id PK
        uuid user_id FK
        varchar feature
        varchar provider
        varchar model
        int input_tokens
        int output_tokens
        int latency_ms
        varchar status
    }
~~~

> `NOTE_TASK`, `NOTE_SKILL`, `BLOCKER` e `LLM_USAGE_LOG` são entidades de apoio. Elas não estavam na lista mínima, mas são necessárias para RF-05, RF-06 e RNF-15.

---

## 2. Entidades

### 2.1 User

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| email | VARCHAR(254) | NOT NULL, UNIQUE, lowercase |
| password_hash | VARCHAR(255) | NOT NULL (Argon2id, formato PHC; [ADR-0006](./adr/0006-autenticacao-e-sessao.md)) |
| display_name | VARCHAR(120) | NULL |
| locale | VARCHAR(10) | NOT NULL, IN (`pt-BR`, `en`, `es`), default `pt-BR` (idioma dos textos da IA; RF-18) |
| weekly_hours_default | SMALLINT | NULL, 1–60 |
| current_job_role | VARCHAR(120) | NULL (cargo hoje; RF-18) |
| experience_years | SMALLINT | NULL, 0–50 |
| current_stack | JSONB | NULL, array de strings (máx. 20) |
| consent_privacy_at | TIMESTAMPTZ | NOT NULL |
| adult_confirmed_at | TIMESTAMPTZ | NOT NULL (confirmação de 18 anos ou mais) |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL |
| deleted_at | TIMESTAMPTZ | NULL (soft delete opcional antes da exclusão definitiva) |
| tour_seen_at | TIMESTAMPTZ | NULL (tour geral concluído, pulado ou fechado; RF-16) |

**Índices:** `UNIQUE(email)`.

### 2.2 LlmProviderConfig

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| user_id | UUID | FK → User.id, NOT NULL, ON DELETE CASCADE |
| provider | VARCHAR(30) | NOT NULL, IN (`anthropic`, `openai`, `xai`, `gemini`, `openai_compatible`) |
| model | VARCHAR(100) | NULL (usa padrão do provedor) |
| base_url | VARCHAR(500) | NULL; obrigatório se `provider = openai_compatible`; apenas https |
| api_key_ciphertext | BYTEA | NOT NULL |
| api_key_iv | BYTEA(12) | NOT NULL |
| api_key_auth_tag | BYTEA(16) | NOT NULL |
| encrypted_dek | BYTEA | NOT NULL |
| dek_iv | BYTEA(12) | NOT NULL |
| dek_auth_tag | BYTEA(16) | NOT NULL |
| kek_version | INT | NOT NULL |
| masked_key | VARCHAR(20) | NOT NULL (ex.: `sk-ant-••••7f3a`) |
| status | VARCHAR(20) | NOT NULL, IN (`valid`, `invalid`, `unverified`), default `unverified` |
| is_active | BOOLEAN | NOT NULL, default true |
| last_tested_at | TIMESTAMPTZ | NULL |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL |

**Regras:** no máximo **uma** configuração ativa por usuário (índice único parcial). Nenhuma coluna guarda a chave em texto puro.

**Índices:** `INDEX(user_id)`; `UNIQUE(user_id) WHERE is_active = true`; `INDEX(kek_version)` (para rotação de KEK).

### 2.3 Roadmap

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| user_id | UUID | FK → User.id, NOT NULL, ON DELETE CASCADE |
| target_role | VARCHAR(120) | NOT NULL, 3–120 caracteres |
| current_job_role | VARCHAR(120) | NOT NULL (`current_role` é palavra reservada do Postgres) |
| experience_years | SMALLINT | NULL, 0–50 |
| current_stack | JSONB | NULL, array de strings (máx. 20) |
| weekly_hours | SMALLINT | NULL, 1–60 |
| target_date | DATE | NULL, futura na criação |
| goals | TEXT | NULL, ≤ 2.000 caracteres |
| job_posting | TEXT | NULL, 100–8.000 caracteres (texto da vaga colado pela pessoa) |
| language | VARCHAR(10) | NOT NULL, default `pt-BR` |
| status | VARCHAR(20) | NOT NULL, IN (`draft`, `active`, `completed`, `archived`), default `draft` |
| prompt_version | VARCHAR(20) | NOT NULL |
| provider / model | VARCHAR | NOT NULL (usado na geração) |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL |

**Índices:** `INDEX(user_id, status)`; `UNIQUE(user_id) WHERE status = 'active'`.

### 2.4 Phase

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| roadmap_id | UUID | FK → Roadmap.id, NOT NULL, ON DELETE CASCADE |
| order_index | SMALLINT | NOT NULL, ≥ 1 |
| title | VARCHAR(160) | NOT NULL |
| objective | TEXT | NOT NULL |
| description | TEXT | NULL |
| topics | JSONB | NOT NULL, default `[]`, array de `{ id, name, summary }` (ver abaixo) |
| estimated_weeks | SMALLINT | NULL, 1–52 |
| status | VARCHAR(20) | NOT NULL, IN (`proposed`, `accepted`, `in_progress`, `completed`, `rejected`), default `proposed` |
| generated_by | VARCHAR(10) | NOT NULL, IN (`ai`, `user`) |
| accepted_at | TIMESTAMPTZ | NULL |
| started_at | TIMESTAMPTZ | NULL (quando virou a fase atual; RF-04) |
| due_date | DATE | NULL (fim do prazo; preenchido em `started_at` e mudado por "Ajustar datas") |
| overdue_dismissed_at | TIMESTAMPTZ | NULL ("Manter as datas"; volta a NULL quando `due_date` muda) |
| completed_at | TIMESTAMPTZ | NULL |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL |

**Índices:** `UNIQUE(roadmap_id, order_index)`; `INDEX(roadmap_id, status)`.

**Formato de `topics`:** `id` é UUID, único na fase; `name` tem até 120 caracteres; `summary` é a frase que explica o tópico, com até 160 caracteres, ou `null`. A ordem do array é a ordem do mapa (RF-04). A IA gera de 3 a 5 tópicos (RF-03).

**Dados antigos:** a migration troca cada string por `{ id, name, summary: null }`, sem apagar nada. Fases com mais de 5 tópicos continuam válidas; o limite vale para gerar e para adicionar.

### 2.5 Task

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| phase_id | UUID | FK → Phase.id, NOT NULL, ON DELETE CASCADE |
| topic_id | UUID | NULL (`id` de um item de `Phase.topics` da mesma fase, conferido no domínio; NULL vai para "Outras tarefas") |
| order_index | SMALLINT | NOT NULL |
| title | VARCHAR(200) | NOT NULL |
| description | TEXT | NULL |
| type | VARCHAR(20) | NOT NULL, IN (`study`, `project`, `practice`, `reading`, `leadership`, `share`, `other`); define a coluna na tela (RF-03) |
| estimated_hours | NUMERIC(5,1) | NULL |
| is_required | BOOLEAN | NOT NULL, default true |
| origin | VARCHAR(20) | NOT NULL, IN (`roadmap`, `blocker`, `interview`), default `roadmap` |
| origin_id | UUID | NULL (Blocker ou InterviewSession de onde veio, sem FK; a tarefa continua se a origem for apagada) |
| origin_text | VARCHAR(500) | NULL (sugestão original, usada para não repetir) |
| status | VARCHAR(20) | NOT NULL, IN (`todo`, `in_progress`, `done`, `skipped`), default `todo` |
| started_at | TIMESTAMPTZ | NULL |
| completed_at | TIMESTAMPTZ | NULL |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL |

**Índices:** `UNIQUE(phase_id, order_index)`; `INDEX(phase_id, status)`; `UNIQUE(origin_id, origin_text) WHERE origin_id IS NOT NULL`.

`origin_id` e `origin_text` são obrigatórios quando `origin` não é `roadmap`. Nesse caso, a tarefa nasce com `is_required = false` (RF-04). Sugestão com mais de 200 caracteres tem o título cortado e o texto inteiro em `description`.

### 2.6 Note

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| user_id | UUID | FK → User.id, NOT NULL, ON DELETE CASCADE |
| roadmap_id | UUID | FK → Roadmap.id, NULL, ON DELETE SET NULL |
| content | TEXT | NOT NULL, 1–5.000 caracteres |
| note_date | DATE | NOT NULL, default data atual |
| mood | VARCHAR(20) | NULL, IN (`confident`, `neutral`, `stuck`, `frustrated`) |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL |

**Índices:** `INDEX(user_id, note_date DESC)`; `INDEX(roadmap_id, note_date DESC)`.

### 2.7 NoteTask (vínculo N:N)

| Campo | Tipo | Restrições |
|---|---|---|
| note_id | UUID | FK → Note.id, ON DELETE CASCADE |
| task_id | UUID | FK → Task.id, ON DELETE CASCADE |

**Restrições:** PK composta `(note_id, task_id)`. Regra de aplicação: nota e tarefa devem pertencer ao mesmo usuário.
**Índices:** `INDEX(task_id)`.

### 2.8 NoteSkill (vínculo N:N, opcional)

| Campo | Tipo | Restrições |
|---|---|---|
| note_id | UUID | FK → Note.id, ON DELETE CASCADE |
| skill_id | UUID | FK → Skill.id, ON DELETE CASCADE |

**Restrições:** PK composta `(note_id, skill_id)`. **Índices:** `INDEX(skill_id)`.

### 2.9 Skill

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| phase_id | UUID | FK → Phase.id, NOT NULL, ON DELETE CASCADE |
| name | VARCHAR(160) | NOT NULL |
| description | TEXT | NULL |
| category | VARCHAR(30) | NULL, IN (`technical`, `architecture`, `leadership`, `communication`, `process`, `other`) |
| kind | VARCHAR(10) | NOT NULL, IN (`hard`, `soft`), default `hard` (grupo exibido no checklist; `category` continua sendo o tema) |
| status | VARCHAR(20) | NOT NULL, IN (`missing`, `in_progress`, `mastered`), default `missing` |
| status_source | VARCHAR(10) | NOT NULL, IN (`ai`, `user`, `evidence`, `default`), default `default` |
| ai_suggested_status | VARCHAR(20) | NULL (sugestão quando a origem é `user` ou `evidence`) |
| previous_status / previous_status_source / previous_suggested_status | VARCHAR | NULL, com os valores dos campos acima; estado antes da última mudança da pessoa, para "Desfazer" (RF-07) |
| ai_rationale | TEXT | NULL |
| evaluated_at | TIMESTAMPTZ | NULL |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL |

**Índices:** `UNIQUE(phase_id, lower(name))`; `INDEX(phase_id, status)`.

### 2.10 SkillValidation

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| skill_id | UUID | FK → Skill.id, NOT NULL, ON DELETE CASCADE |
| user_id | UUID | FK → User.id, NOT NULL, ON DELETE CASCADE |
| url | TEXT | NOT NULL, deve começar com `https://` |
| evidence_type | VARCHAR(20) | NOT NULL, IN (`course`, `certificate`, `project`, `article`, `other`) |
| verdict | VARCHAR(25) | NOT NULL, IN (`pending`, `validated`, `partially_validated`, `rejected`, `unverifiable`), default `pending` |
| confidence | NUMERIC(3,2) | NULL, 0–1 |
| justification | TEXT | NULL |
| fetched_title | VARCHAR(300) | NULL |
| error_code | VARCHAR(40) | NULL |
| prompt_version | VARCHAR(20) | NULL |
| created_at / evaluated_at | TIMESTAMPTZ | created_at NOT NULL |

**Índices:** `INDEX(skill_id, created_at DESC)`; `INDEX(user_id)`.

### 2.11 Blocker (apoio ao RF-06)

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| user_id | UUID | FK → User.id, NOT NULL, ON DELETE CASCADE |
| roadmap_id | UUID | FK → Roadmap.id, NOT NULL, ON DELETE CASCADE |
| task_id | UUID | FK → Task.id, NULL, ON DELETE CASCADE |
| skill_id | UUID | FK → Skill.id, NULL, ON DELETE CASCADE |
| severity | VARCHAR(10) | NOT NULL, IN (`low`, `medium`, `high`) |
| status | VARCHAR(10) | NOT NULL, IN (`open`, `resolved`, `dismissed`), default `open` |
| summary | TEXT | NOT NULL |
| evidence_note_ids | JSONB | NOT NULL, array de UUIDs de Note |
| suggestions | JSONB | NOT NULL, array de strings |
| detected_at | TIMESTAMPTZ | NOT NULL |
| resolved_at | TIMESTAMPTZ | NULL |

**Restrições:** CHECK de exatamente um entre `task_id` e `skill_id`.
**Índices:** `INDEX(user_id, status)`; `INDEX(roadmap_id, status)`; `UNIQUE(task_id) WHERE status = 'open'`; `UNIQUE(skill_id) WHERE status = 'open'`.

### 2.12 InterviewSession

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| user_id | UUID | FK → User.id, NOT NULL, ON DELETE CASCADE |
| roadmap_id | UUID | FK → Roadmap.id, NOT NULL, ON DELETE CASCADE |
| phase_id | UUID | FK → Phase.id, NULL, ON DELETE SET NULL |
| type | VARCHAR(15) | NOT NULL, IN (`technical`, `behavioral`, `mixed`) |
| level | VARCHAR(10) | NOT NULL, IN (`intern`, `junior`, `mid`, `senior`, `lead`) |
| question_count | SMALLINT | NOT NULL, 3–15, default 5 |
| status | VARCHAR(15) | NOT NULL, IN (`in_progress`, `completed`, `ended_early`), default `in_progress` |
| overall_score | NUMERIC(3,2) | NULL, 1–5 |
| recommendation | VARCHAR(15) | NULL, IN (`strong_hire`, `hire`, `lean_hire`, `no_hire`) |
| final_feedback | JSONB | NULL (resumo, lacunas, plano sugerido) |
| prompt_version | VARCHAR(20) | NOT NULL |
| started_at | TIMESTAMPTZ | NOT NULL |
| ended_at | TIMESTAMPTZ | NULL |

**Índices:** `INDEX(user_id, started_at DESC)`; `INDEX(roadmap_id)`.

### 2.13 InterviewMessage

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| session_id | UUID | FK → InterviewSession.id, NOT NULL, ON DELETE CASCADE |
| sequence | INT | NOT NULL, ≥ 1 |
| role | VARCHAR(10) | NOT NULL, IN (`interviewer`, `candidate`, `system`) |
| kind | VARCHAR(15) | NOT NULL, IN (`question`, `answer`, `feedback`, `final_feedback`) |
| content | TEXT | NOT NULL, ≤ 10.000 caracteres |
| feedback | JSONB | NULL (nota 1–5, pontos fortes, melhorias, resposta-modelo) |
| created_at | TIMESTAMPTZ | NOT NULL |

**Índices:** `UNIQUE(session_id, sequence)`.

### 2.14 PortfolioSummary

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| phase_id | UUID | FK → Phase.id, NOT NULL, ON DELETE CASCADE |
| user_id | UUID | FK → User.id, NOT NULL, ON DELETE CASCADE |
| format | VARCHAR(20) | NOT NULL, IN (`linkedin_post`, `github_readme`) |
| tone | VARCHAR(15) | NOT NULL, IN (`professional`, `casual`, `technical`), default `professional` |
| content | TEXT | NOT NULL (gerado pela IA) |
| edited_content | TEXT | NULL (versão editada pelo usuário; prevalece na exibição) |
| is_draft | BOOLEAN | NOT NULL (true se fase ainda não concluída) |
| prompt_version | VARCHAR(20) | NOT NULL |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL |

**Índices:** `INDEX(phase_id, format, created_at DESC)`; `INDEX(user_id)`.

### 2.15 LlmUsageLog (apoio ao RNF-15)

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| user_id | UUID | FK → User.id, NOT NULL, ON DELETE CASCADE |
| feature | VARCHAR(40) | NOT NULL (ex.: `roadmap_generation`, `blocker_detection`) |
| provider | VARCHAR(30) | NOT NULL |
| model | VARCHAR(100) | NULL |
| prompt_version | VARCHAR(20) | NULL |
| input_tokens / output_tokens | INT | NULL |
| latency_ms | INT | NOT NULL |
| status | VARCHAR(30) | NOT NULL (`ok`, `cancelled` ou código de erro do RNF-14) |
| request_id | VARCHAR(64) | NULL |
| created_at | TIMESTAMPTZ | NOT NULL |

**Regras:** nunca armazenar prompt, resposta ou chave.
**Índices:** `INDEX(user_id, created_at DESC)`; `INDEX(feature, status)`.

### 2.16 IdempotencyKey (apoio à idempotência)

Ver [10-PRACTICES.md §6](./10-PRACTICES.md#6-idempotência-obrigatória).

| Campo | Tipo | Restrições |
|---|---|---|
| user_id | UUID | FK → User.id, NOT NULL, ON DELETE CASCADE |
| key | UUID | NOT NULL (header `Idempotency-Key`) |
| request_method / request_path | VARCHAR | NOT NULL |
| request_hash | VARCHAR(64) | NOT NULL (SHA-256 do corpo) |
| status | VARCHAR(15) | NOT NULL, IN (`processing`, `completed`) |
| response_status | SMALLINT | NULL até concluir |
| response_body | JSONB | NULL até concluir; nunca contém chave BYOK |
| created_at | TIMESTAMPTZ | NOT NULL |
| expires_at | TIMESTAMPTZ | NOT NULL (created_at + 24 h) |

**Restrições:** PK composta `(user_id, key)`.
**Índices:** `INDEX(expires_at)` (limpeza periódica de chaves expiradas).

### 2.17 Session (apoio à autenticação)

Ver [ADR-0006](./adr/0006-autenticacao-e-sessao.md).

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| user_id | UUID | FK → User.id, NOT NULL, ON DELETE CASCADE |
| token_hash | BYTEA | NOT NULL, UNIQUE (SHA-256 do token do cookie; o token em si nunca é gravado) |
| created_at | TIMESTAMPTZ | NOT NULL |
| expires_at | TIMESTAMPTZ | NOT NULL (último uso + 24 h, nunca depois de created_at + 30 dias) |

**Índices:** `UNIQUE(token_hash)`; `INDEX(user_id)`; `INDEX(expires_at)` (limpeza de sessões expiradas).

### 2.18 LoginThrottle (apoio ao bloqueio de login)

Uma linha por e-mail com falhas recentes. Guarda o hash do e-mail, não o e-mail, porque também registra tentativas para e-mails sem conta.

| Campo | Tipo | Restrições |
|---|---|---|
| email_hash | BYTEA | PK (SHA-256 do e-mail normalizado) |
| failure_count | SMALLINT | NOT NULL |
| window_started_at | TIMESTAMPTZ | NOT NULL (primeira falha da janela de 15 min) |
| blocked_until | TIMESTAMPTZ | NULL |

**Regras:** login com sucesso apaga a linha; falha fora da janela reinicia a contagem; a 5ª falha dentro da janela define `blocked_until = agora + 15 min`.

### 2.19 SkillTask (vínculo N:N, base do progresso individual da skill)

| Campo | Tipo | Restrições |
|---|---|---|
| skill_id | UUID | FK → Skill.id, ON DELETE CASCADE |
| task_id | UUID | FK → Task.id, ON DELETE CASCADE |

**Restrições:** PK composta `(skill_id, task_id)`. Regra de aplicação: skill e tarefa devem ser da mesma fase. **Índices:** `INDEX(task_id)`.

**Regras:** o progresso da skill (RF-07) não é coluna: é calculado com as tarefas ligadas (`done` dividido por ligadas que não são `skipped`).

### 2.20 Notification (RF-17)

| Campo | Tipo | Restrições |
|---|---|---|
| id | UUID | PK |
| user_id | UUID | FK → User.id, NOT NULL, ON DELETE CASCADE |
| kind | VARCHAR(30) | NOT NULL, IN (`roadmap_ready`, `blocker_found`, `evidence_validated`, `key_rejected`, `key_limit`, `phase_deadline`, `phase_completed`, `diary_reminder`, `password_changed`) |
| subject_id | UUID | NULL (roadmap, bloqueio, validação, fase ou configuração de IA do aviso) |
| params | JSONB | NOT NULL, default `{}` (valores do texto, como o nome da skill; nunca trecho de nota nem chave) |
| dedupe_key | VARCHAR(120) | NOT NULL (identifica o acontecimento) |
| read_at | TIMESTAMPTZ | NULL |
| created_at | TIMESTAMPTZ | NOT NULL |

**Restrições:** `UNIQUE(user_id, dedupe_key)`, que garante um aviso por acontecimento.
**Índices:** `INDEX(user_id, created_at DESC, id DESC)`; `INDEX(user_id) WHERE read_at IS NULL`; `INDEX(created_at)` (limpeza após 90 dias).

### 2.21 NotificationPreference (RF-17)

| Campo | Tipo | Restrições |
|---|---|---|
| user_id | UUID | FK → User.id, NOT NULL, ON DELETE CASCADE |
| category | VARCHAR(20) | NOT NULL, IN (`blockers_skills`, `roadmap_phases`, `ai_key`, `diary_reminder`) |
| in_app | BOOLEAN | NOT NULL |
| email | BOOLEAN | NOT NULL |

**Restrições:** PK composta `(user_id, category)`.

**Regras:** sem linha, vale o padrão do RF-17. Segurança da conta não tem linha, porque não pode ser desligada.

---

## 3. Relacionamentos

| Origem | Relação | Destino | Exclusão |
|---|---|---|---|
| User | 1:N | LlmProviderConfig, Roadmap, Note, InterviewSession, LlmUsageLog, IdempotencyKey, Session, Notification, NotificationPreference | CASCADE |
| Roadmap | 1:N | Phase, Blocker, InterviewSession | CASCADE |
| Roadmap | 1:N | Note | SET NULL em `roadmap_id` |
| Phase | 1:N | Task, Skill, PortfolioSummary | CASCADE |
| Note | N:N | Task (via NoteTask) | CASCADE nos vínculos |
| Note | N:N | Skill (via NoteSkill) | CASCADE nos vínculos |
| Skill | N:N | Task (via SkillTask) | CASCADE nos vínculos |
| Skill | 1:N | SkillValidation | CASCADE |
| Task / Skill | 1:N | Blocker | CASCADE |
| InterviewSession | 1:N | InterviewMessage | CASCADE |
| Phase | 1:N | InterviewSession | SET NULL em `phase_id` |

## 4. Máquinas de estado

~~~text
Roadmap:  draft -> active -> completed
                  active -> archived ; draft -> archived

Phase:    proposed -> accepted -> in_progress -> completed
          proposed -> rejected -> proposed (ao regenerar ou escrever a fase)

Task:     todo -> in_progress -> done
          todo|in_progress -> skipped
          done|skipped -> todo (até a fase ser concluída)

Skill:    missing -> in_progress -> mastered (qualquer transição manual permitida)

InterviewSession: in_progress -> completed | ended_early
~~~

## 5. Regras de integridade

1. Todo acesso filtra por `user_id` do usuário autenticado (RNF-09).
2. Vínculos NoteTask/NoteSkill só entre registros do mesmo usuário; SkillTask só entre registros da mesma fase.
3. Fase N+1 só pode ser aceita se a fase N estiver `accepted`, `in_progress` ou `completed` (RF-04).
4. `Skill.status_source = user` impede sobrescrita automática (RF-07).
5. Exclusão de conta remove em cascata todas as entidades, inclusive `LlmProviderConfig` (RF-11).
6. O fim das fases seguintes não é guardado: é calculado a partir do `due_date` da fase atual e das semanas estimadas (RF-04).
7. Exportação de dados nunca inclui campos criptográficos de `LlmProviderConfig` (RF-11).
8. Excluir um roadmap (RF-19) é uma transação só. Ela apaga também as `Notification` cujo `subject_id` é o roadmap ou uma fase, um bloqueio ou uma validação dele, porque esse campo não tem FK.
