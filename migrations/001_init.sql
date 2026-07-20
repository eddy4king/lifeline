-- LifeLine schema (Track B): Postgres + PostGIS.
-- Applied automatically at startup via `sqlx::migrate!` when the `postgres`
-- feature is enabled and DATABASE_URL points at a reachable server.
--
-- Geo-matching design (PRD §13.4 cost control):
--   * Donor location is stored as a `geography(Point, 4326)` so distances are
--     measured in *meters on the sphere* — no manual SRID math.
--   * The first-pass candidate filter is `ST_DWithin(geog, point, radius_m)`,
--     served by a GiST index. Blood-type compatibility + ranking + geofence
--     expansion are then done in Rust (see src/matching.rs, src/store_pg.rs).

CREATE EXTENSION IF NOT EXISTS postgis;

CREATE TABLE IF NOT EXISTS donors (
    id              TEXT PRIMARY KEY,
    phone           TEXT NOT NULL,
    blood_type      TEXT NOT NULL,
    city            TEXT NOT NULL,
    lat             DOUBLE PRECISION NOT NULL,
    lng             DOUBLE PRECISION NOT NULL,
    geog            GEOGRAPHY(Point, 4326) NOT NULL,
    verification    TEXT NOT NULL DEFAULT 'Unverified',
    availability    TEXT NOT NULL DEFAULT 'EligibleNow',
    eligible_from   TIMESTAMPTZ,
    ranking_score   DOUBLE PRECISION NOT NULL DEFAULT 0,
    donation_count  INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS donors_geog_idx  ON donors USING GIST (geog);
CREATE INDEX IF NOT EXISTS donors_avail_idx ON donors (availability);

CREATE TABLE IF NOT EXISTS institutions (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    license_number  TEXT NOT NULL,
    lat             DOUBLE PRECISION NOT NULL,
    lng             DOUBLE PRECISION NOT NULL,
    verified        BOOLEAN NOT NULL DEFAULT FALSE,
    ranking_score   DOUBLE PRECISION NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS inst_geog_idx ON institutions USING GIST (ST_SetSRID(ST_MakePoint(lng, lat), 4326)::geography);

CREATE TABLE IF NOT EXISTS requests (
    id                TEXT PRIMARY KEY,
    requester_phone   TEXT NOT NULL,
    blood_type        TEXT NOT NULL,
    units             INTEGER NOT NULL,
    hospital          TEXT NOT NULL,
    lat               DOUBLE PRECISION NOT NULL,
    lng               DOUBLE PRECISION NOT NULL,
    urgency           TEXT NOT NULL DEFAULT 'Urgent',
    status            TEXT NOT NULL DEFAULT 'Open',
    geofence_km       DOUBLE PRECISION NOT NULL DEFAULT 5,
    notified_donor_ids JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS requests_geog_idx ON requests USING GIST (ST_SetSRID(ST_MakePoint(lng, lat), 4326)::geography);

CREATE TABLE IF NOT EXISTS health_ids (
    id                TEXT PRIMARY KEY,
    subscriber_phone  TEXT NOT NULL UNIQUE,
    blood_type        TEXT NOT NULL,
    allergies         JSONB NOT NULL DEFAULT '[]'::jsonb,
    conditions        JSONB NOT NULL DEFAULT '[]'::jsonb,
    medications       JSONB NOT NULL DEFAULT '[]'::jsonb,
    emergency_contact TEXT NOT NULL,
    organ_donor       BOOLEAN NOT NULL DEFAULT FALSE,
    encrypted         BOOLEAN NOT NULL DEFAULT TRUE
);
