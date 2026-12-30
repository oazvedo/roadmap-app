ALTER TABLE skills
    ADD COLUMN previous_status VARCHAR(20)
        CHECK (previous_status IN ('missing', 'in_progress', 'mastered')),
    ADD COLUMN previous_status_source VARCHAR(10)
        CHECK (previous_status_source IN ('ai', 'user', 'evidence', 'default')),
    ADD COLUMN previous_suggested_status VARCHAR(20)
        CHECK (previous_suggested_status IN ('missing', 'in_progress', 'mastered'));
