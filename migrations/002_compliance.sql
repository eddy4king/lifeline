-- LifeLine compliance migration (PRD §15): persist consent records and add the
-- fully-access-logged health-ID audit table. Idempotent (ADD COLUMN IF NOT EXISTS)
-- so it is safe to re-run against an existing schema.

-- Consent is special-category personal data; keep it as JSONB so the consent
-- version + scopes + withdrawal timestamp travel with each record.
ALTER TABLE IF EXISTS donors
    ADD COLUMN IF NOT EXISTS consent JSONB NOT NULL DEFAULT '{"version":"2026-07-19","granted_at":"2026-07-19T00:00:00Z","scopes":["matching"],"withdrawn_at":null}'::jsonb;

ALTER TABLE IF EXISTS institutions
    ADD COLUMN IF NOT EXISTS consent JSONB NOT NULL DEFAULT '{"version":"2026-07-19","granted_at":"2026-07-19T00:00:00Z","scopes":["matching"],"withdrawn_at":null}'::jsonb;

ALTER TABLE IF EXISTS health_ids
    ADD COLUMN IF NOT EXISTS consent JSONB NOT NULL DEFAULT '{"version":"2026-07-19","granted_at":"2026-07-19T00:00:00Z","scopes":["health-id"],"withdrawn_at":null}'::jsonb;

-- Full access log for the (logically separate) Emergency Health ID store.
-- Regulators ask for this log first (PRD constraints).
CREATE TABLE IF NOT EXISTS access_audit (
    id          BIGSERIAL PRIMARY KEY,
    at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    subject     TEXT NOT NULL,
    accessor    TEXT NOT NULL,
    reason      TEXT NOT NULL,
    full_access BOOLEAN NOT NULL DEFAULT FALSE,
    outcome     TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS access_audit_at_idx ON access_audit (at);
CREATE INDEX IF NOT EXISTS access_audit_subject_idx ON access_audit (subject);
CREATE INDEX IF NOT EXISTS access_audit_accessor_idx ON access_audit (accessor);
