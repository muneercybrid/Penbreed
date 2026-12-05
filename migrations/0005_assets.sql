CREATE TABLE assets (
    id          UUID PRIMARY KEY,
    engagement_id UUID,
    ip_address  TEXT NOT NULL,
    hostname    TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE(ip_address)
);

CREATE TABLE asset_services (
    id          UUID PRIMARY KEY,
    asset_id    UUID NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    port        INTEGER NOT NULL,
    protocol    TEXT NOT NULL,
    service     TEXT,
    version     TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE(asset_id, port, protocol)
);
