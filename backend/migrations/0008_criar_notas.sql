CREATE TABLE notes (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    roadmap_id UUID REFERENCES roadmaps (id) ON DELETE SET NULL,
    content TEXT NOT NULL CHECK (char_length(content) BETWEEN 1 AND 5000),
    note_date DATE NOT NULL DEFAULT CURRENT_DATE,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL
);

CREATE INDEX notes_user_id_note_date ON notes (user_id, note_date DESC);
CREATE INDEX notes_roadmap_id_note_date ON notes (roadmap_id, note_date DESC);
