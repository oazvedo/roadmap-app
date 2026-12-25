ALTER TABLE tasks
    ADD COLUMN origin VARCHAR(20) NOT NULL DEFAULT 'roadmap'
        CHECK (origin IN ('roadmap', 'blocker', 'interview')),
    ADD COLUMN origin_id UUID,
    ADD COLUMN origin_text VARCHAR(500),
    ADD CHECK (origin = 'roadmap' OR num_nonnulls(origin_id, origin_text) = 2);

CREATE UNIQUE INDEX tasks_origem_unica ON tasks (origin_id, origin_text) WHERE origin_id IS NOT NULL;
