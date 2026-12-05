CREATE TABLE audit_logs (
    id            UUID PRIMARY KEY,
    task_id       UUID REFERENCES security_tasks(id) ON DELETE SET NULL,
    action        TEXT NOT NULL,
    details       TEXT NOT NULL,
    prev_hash     TEXT NOT NULL,
    hash          TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_audit_logs_created_at ON audit_logs(created_at DESC);
