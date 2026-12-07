-- Phase 1 schema: MahaRERA project-level data (no buyer/seller names, no per-flat sales yet).
CREATE TABLE IF NOT EXISTS area (
    id   BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);
CREATE TABLE IF NOT EXISTS developer (
    id   BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);
CREATE TABLE IF NOT EXISTS project (
    id              BIGSERIAL PRIMARY KEY,
    rera_number     TEXT NOT NULL UNIQUE,
    name            TEXT NOT NULL,
    developer_id    BIGINT NOT NULL REFERENCES developer(id),
    area_id         BIGINT NOT NULL REFERENCES area(id),
    address         TEXT,
    status          TEXT NOT NULL DEFAULT 'UNKNOWN'
                    CHECK (status IN ('UNDER_CONSTRUCTION','COMPLETED','LAPSED','UNKNOWN')),
    possession_date DATE,
    source_url      TEXT,
    raw_key         TEXT,                       -- MinIO object holding the original payload
    fetched_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS project_area_idx ON project(area_id);
CREATE INDEX IF NOT EXISTS project_developer_idx ON project(developer_id);
CREATE INDEX IF NOT EXISTS project_status_idx ON project(status);

CREATE TABLE IF NOT EXISTS building (
    id         BIGSERIAL PRIMARY KEY,
    project_id BIGINT NOT NULL REFERENCES project(id) ON DELETE CASCADE,
    name       TEXT NOT NULL,
    UNIQUE (project_id, name)
);
CREATE TABLE IF NOT EXISTS inventory (
    id               BIGSERIAL PRIMARY KEY,
    building_id      BIGINT NOT NULL REFERENCES building(id) ON DELETE CASCADE,
    unit_type        TEXT NOT NULL,
    carpet_area_sqft NUMERIC(8,2) NOT NULL CHECK (carpet_area_sqft > 0),
    total_units      INT NOT NULL CHECK (total_units >= 0),
    booked_units     INT NOT NULL CHECK (booked_units >= 0),
    CHECK (booked_units <= total_units),
    UNIQUE (building_id, unit_type, carpet_area_sqft)
);
