-- no-transaction
-- Migration 6, spec §5.14 (revision 4, ADR 0017): region-neutral core.
--
-- 1. `actor.legal_form` values become region-neutral: 'ev' → 'registered',
--    'nev' → 'unregistered' (§5.3). SQLite cannot alter a CHECK
--    constraint, so the actor table is rebuilt (create new, copy with
--    mapping, drop, rename, recreate the index). Foreign keys must be off
--    during the rebuild, and PRAGMA foreign_keys is a no-op inside a
--    transaction, hence "-- no-transaction" on the first line.
-- 2. `instance.default_timezone` column default becomes 'UTC' (neutral
--    default, §5.14); the row itself is synced from `[instance]` on every
--    start (§5.3), so existing rows keep their value until then.

PRAGMA foreign_keys=OFF;

CREATE TABLE actor_new (
    id              INTEGER PRIMARY KEY,
    kind            TEXT    NOT NULL CHECK (kind IN ('group', 'relay')),
    slug            TEXT    NOT NULL UNIQUE,   -- immutable
    ap_id           TEXT    NOT NULL UNIQUE,   -- https://domain/v/{slug} or /relay
    name            TEXT    NOT NULL,
    summary         TEXT    NOT NULL DEFAULT '',
    category        TEXT,
    legal_form      TEXT    CHECK (legal_form IS NULL OR legal_form IN ('registered', 'unregistered')),
    register_nr     TEXT,
    register_court  TEXT,
    website         TEXT,
    street          TEXT,
    postal_code     TEXT,
    locality        TEXT,
    lat             REAL,
    lon             REAL,
    osm_ref         TEXT,
    status          TEXT    NOT NULL DEFAULT 'pending'
                            CHECK (status IN ('pending', 'active', 'suspended', 'rejected', 'deleted')),
    status_reason   TEXT,
    approved_at     TEXT,
    discoverable    INTEGER NOT NULL DEFAULT 1 CHECK (discoverable IN (0, 1)),
    private_key_pem TEXT,                     -- NULL after the deletion is delivered
    public_key_pem  TEXT    NOT NULL,
    created_at      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated_at      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

INSERT INTO actor_new (id, kind, slug, ap_id, name, summary, category, legal_form, register_nr, register_court, website, street, postal_code, locality, lat, lon, osm_ref, status, status_reason, approved_at, discoverable, private_key_pem, public_key_pem, created_at, updated_at)
SELECT id, kind, slug, ap_id, name, summary, category,
       CASE legal_form WHEN 'ev' THEN 'registered' WHEN 'nev' THEN 'unregistered' ELSE legal_form END,
       register_nr, register_court, website, street, postal_code, locality, lat, lon, osm_ref,
       status, status_reason, approved_at, discoverable, private_key_pem, public_key_pem, created_at, updated_at
FROM actor;

DROP TABLE actor;
ALTER TABLE actor_new RENAME TO actor;

-- Index of spec §5.3: actor(kind, status, category)
CREATE INDEX actor_kind_status_category_idx ON actor (kind, status, category);

-- Neutral default for a fresh instance row (§5.14); the row is synced from
-- [instance] on every start, so this only affects the column default.
CREATE TABLE instance_new (
    id          INTEGER PRIMARY KEY CHECK (id = 1),
    domain      TEXT    NOT NULL,
    name        TEXT    NOT NULL DEFAULT 'ClubPub',
    description TEXT    NOT NULL DEFAULT '',
    default_timezone TEXT NOT NULL DEFAULT 'UTC',
    created_at  TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

INSERT INTO instance_new (id, domain, name, description, default_timezone, created_at)
SELECT id, domain, name, description, default_timezone, created_at FROM instance;

DROP TABLE instance;
ALTER TABLE instance_new RENAME TO instance;

PRAGMA foreign_keys=ON;
