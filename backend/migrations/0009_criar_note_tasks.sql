CREATE TABLE note_tasks (
    note_id UUID NOT NULL REFERENCES notes (id) ON DELETE CASCADE,
    task_id UUID NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    PRIMARY KEY (note_id, task_id)
);

CREATE INDEX note_tasks_task_id ON note_tasks (task_id);
