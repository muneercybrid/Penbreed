CREATE TABLE security_tasks (
    id            UUID PRIMARY KEY,
    name          TEXT NOT NULL,
    tool_id       TEXT NOT NULL,
    target        TEXT NOT NULL,
    status        TEXT NOT NULL DEFAULT 'pending',
    exit_code     INTEGER,
    stdout        TEXT DEFAULT '',
    stderr        TEXT DEFAULT '',
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    started_at    TIMESTAMPTZ,
    completed_at  TIMESTAMPTZ
);

CREATE TABLE task_events (
    id            UUID PRIMARY KEY,
    task_id       UUID NOT NULL REFERENCES security_tasks(id) ON DELETE CASCADE,
    event_type    TEXT NOT NULL,
    message       TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
