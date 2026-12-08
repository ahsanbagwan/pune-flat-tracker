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
    project_key     TEXT NOT NULL UNIQUE,       -- RERA number, or a legacy code for pre-RERA projects
    rera_number     TEXT,                       -- NULL for old projects that were never RERA-registered
    name            TEXT NOT NULL,
    developer_id    BIGINT NOT NULL REFERENCES developer(id),
    area_id         BIGINT NOT NULL REFERENCES area(id),
    address         TEXT,
    status          TEXT NOT NULL DEFAULT 'UNKNOWN'
                    CHECK (status IN ('UNDER_CONSTRUCTION','COMPLETED','LAPSED','UNKNOWN')),
    possession_date DATE,
    source_url      TEXT,
    raw_key         TEXT,                       -- MinIO object holding the original payload
    fetched_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (rera_number IS NOT NULL OR project_key LIKE 'OLD-%')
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

-- Asking prices (current listings) and registered sale prices, per flat. No party names.
-- is_demo marks generated data so it can never be mistaken for real figures.
CREATE TABLE IF NOT EXISTS listing (
    id               BIGSERIAL PRIMARY KEY,
    building_id      BIGINT NOT NULL REFERENCES building(id) ON DELETE CASCADE,
    flat_number      TEXT NOT NULL,
    unit_type        TEXT NOT NULL,
    carpet_area_sqft NUMERIC(8,2) NOT NULL CHECK (carpet_area_sqft > 0),
    asking_price_inr BIGINT NOT NULL CHECK (asking_price_inr > 0),
    captured_on      DATE NOT NULL,
    source           TEXT NOT NULL,
    is_demo          BOOLEAN NOT NULL DEFAULT false,
    UNIQUE (building_id, flat_number, captured_on, source)
);
CREATE INDEX IF NOT EXISTS listing_building_idx ON listing(building_id);

CREATE TABLE IF NOT EXISTS sale_transaction (
    id                  BIGSERIAL PRIMARY KEY,
    building_id         BIGINT NOT NULL REFERENCES building(id) ON DELETE CASCADE,
    flat_number         TEXT NOT NULL,
    unit_type           TEXT NOT NULL,
    carpet_area_sqft    NUMERIC(8,2) NOT NULL CHECK (carpet_area_sqft > 0),
    agreement_value_inr BIGINT NOT NULL CHECK (agreement_value_inr > 0),
    registered_on       DATE NOT NULL,
    source              TEXT NOT NULL,
    is_demo             BOOLEAN NOT NULL DEFAULT false,
    UNIQUE (building_id, flat_number, registered_on, source)
);
CREATE INDEX IF NOT EXISTS sale_building_idx ON sale_transaction(building_id);
