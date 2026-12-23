CREATE TABLE blockers (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    roadmap_id UUID NOT NULL REFERENCES roadmaps (id) ON DELETE CASCADE,
    task_id UUID REFERENCES tasks (id) ON DELETE CASCADE,
    skill_id UUID REFERENCES skills (id) ON DELETE CASCADE,
    severity VARCHAR(10) NOT NULL CHECK (severity IN ('low', 'medium', 'high')),
    status VARCHAR(10) NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'resolved', 'dismissed')),
    summary TEXT NOT NULL,
    evidence_note_ids JSONB NOT NULL CHECK (jsonb_typeof(evidence_note_ids) = 'array'),
    suggestions JSONB NOT NULL CHECK (jsonb_typeof(suggestions) = 'array'),
    detected_at TIMESTAMPTZ NOT NULL,
    resolved_at TIMESTAMPTZ,
    CHECK (num_nonnulls(task_id, skill_id) = 1)
);

CREATE INDEX blockers_user_id_status ON blockers (user_id, status);
CREATE INDEX blockers_roadmap_id_status ON blockers (roadmap_id, status);
CREATE UNIQUE INDEX blockers_tarefa_aberta ON blockers (task_id) WHERE status = 'open';
CREATE UNIQUE INDEX blockers_skill_aberta ON blockers (skill_id) WHERE status = 'open';
