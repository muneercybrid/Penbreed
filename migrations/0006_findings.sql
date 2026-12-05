CREATE TABLE findings (
    id            UUID PRIMARY KEY,
    asset_id      UUID REFERENCES assets(id) ON DELETE CASCADE,
    task_id       UUID REFERENCES security_tasks(id) ON DELETE SET NULL,
    tool_id       TEXT NOT NULL,
    template_id   TEXT,
    title         TEXT NOT NULL,
    description   TEXT,
    severity      TEXT NOT NULL,
    cvss_score    NUMERIC(3,1),
    cve_id        TEXT,
    host          TEXT NOT NULL,
    matched_at    TEXT,
    evidence      TEXT,
    remediation   TEXT,
    references_json JSONB,
    raw_json      JSONB,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_findings_severity ON findings(severity);
CREATE INDEX idx_findings_host ON findings(host);
CREATE INDEX idx_findings_created_at ON findings(created_at DESC);
CREATE UNIQUE INDEX idx_findings_dedup
    ON findings (tool_id, template_id, host, matched_at)
    WHERE template_id IS NOT NULL;
