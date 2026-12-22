CREATE TABLE roadmaps (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    target_role VARCHAR(120) NOT NULL CHECK (char_length(target_role) >= 3),
    current_job_role VARCHAR(120) NOT NULL,
    experience_years SMALLINT CHECK (experience_years BETWEEN 0 AND 50),
    current_stack JSONB CHECK (jsonb_typeof(current_stack) = 'array'),
    weekly_hours SMALLINT CHECK (weekly_hours BETWEEN 1 AND 60),
    target_date DATE,
    goals TEXT CHECK (char_length(goals) <= 2000),
    language VARCHAR(10) NOT NULL DEFAULT 'pt-BR',
    status VARCHAR(20) NOT NULL DEFAULT 'draft'
        CHECK (status IN ('draft', 'active', 'completed', 'archived')),
    prompt_version VARCHAR(20) NOT NULL,
    provider VARCHAR(30) NOT NULL
        CHECK (provider IN ('anthropic', 'openai', 'xai', 'openai_compatible')),
    model VARCHAR(100) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL
);

CREATE INDEX roadmaps_user_id_status ON roadmaps (user_id, status);
CREATE UNIQUE INDEX roadmaps_user_ativo ON roadmaps (user_id) WHERE status = 'active';

CREATE TABLE phases (
    id UUID PRIMARY KEY,
    roadmap_id UUID NOT NULL REFERENCES roadmaps (id) ON DELETE CASCADE,
    order_index SMALLINT NOT NULL CHECK (order_index >= 1),
    title VARCHAR(160) NOT NULL,
    objective TEXT NOT NULL,
    description TEXT,
    topics JSONB NOT NULL DEFAULT '[]' CHECK (jsonb_typeof(topics) = 'array'),
    estimated_weeks SMALLINT CHECK (estimated_weeks BETWEEN 1 AND 52),
    status VARCHAR(20) NOT NULL DEFAULT 'proposed'
        CHECK (status IN ('proposed', 'accepted', 'in_progress', 'completed', 'rejected')),
    generated_by VARCHAR(10) NOT NULL CHECK (generated_by IN ('ai', 'user')),
    accepted_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    UNIQUE (roadmap_id, order_index)
);

CREATE INDEX phases_roadmap_id_status ON phases (roadmap_id, status);

CREATE TABLE tasks (
    id UUID PRIMARY KEY,
    phase_id UUID NOT NULL REFERENCES phases (id) ON DELETE CASCADE,
    order_index SMALLINT NOT NULL,
    title VARCHAR(200) NOT NULL,
    description TEXT,
    type VARCHAR(20) NOT NULL
        CHECK (type IN ('study', 'project', 'practice', 'reading', 'leadership', 'other')),
    estimated_hours NUMERIC(5, 1),
    is_required BOOLEAN NOT NULL DEFAULT true,
    status VARCHAR(20) NOT NULL DEFAULT 'todo'
        CHECK (status IN ('todo', 'in_progress', 'done', 'skipped')),
    started_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    UNIQUE (phase_id, order_index)
);

CREATE INDEX tasks_phase_id_status ON tasks (phase_id, status);

CREATE TABLE skills (
    id UUID PRIMARY KEY,
    phase_id UUID NOT NULL REFERENCES phases (id) ON DELETE CASCADE,
    name VARCHAR(160) NOT NULL,
    description TEXT,
    category VARCHAR(30)
        CHECK (category IN ('technical', 'architecture', 'leadership', 'communication', 'process', 'other')),
    kind VARCHAR(10) NOT NULL DEFAULT 'hard' CHECK (kind IN ('hard', 'soft')),
    status VARCHAR(20) NOT NULL DEFAULT 'missing'
        CHECK (status IN ('missing', 'in_progress', 'mastered')),
    status_source VARCHAR(10) NOT NULL DEFAULT 'default'
        CHECK (status_source IN ('ai', 'user', 'evidence', 'default')),
    ai_suggested_status VARCHAR(20)
        CHECK (ai_suggested_status IN ('missing', 'in_progress', 'mastered')),
    ai_rationale TEXT,
    evaluated_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL
);

CREATE UNIQUE INDEX skills_phase_id_nome ON skills (phase_id, lower(name));
CREATE INDEX skills_phase_id_status ON skills (phase_id, status);

CREATE TABLE skill_tasks (
    skill_id UUID NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
    task_id UUID NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    PRIMARY KEY (skill_id, task_id)
);

CREATE INDEX skill_tasks_task_id ON skill_tasks (task_id);
