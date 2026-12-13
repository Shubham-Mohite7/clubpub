-- no-transaction
-- Migration 2, actor part (spec §5.3 revision 2): status gains `rejected`
-- and `deleted`; new columns legal_form, register_court, status_reason,
-- approved_at, discoverable (default 1); private_key_pem becomes nullable
-- (NULL after the deletion is delivered). instance gains default_timezone.
--
-- SQLite cannot alter a CHECK constraint, so the actor table is rebuilt
-- (create new, copy, drop, rename, recreate the index). Foreign keys must
-- be off during the rebuild, and PRAGMA foreign_keys is a no-op inside a
-- transaction, hence "-- no-transaction" on the first line.

PRAGMA foreign_keys=OFF;

CREATE TABLE actor_new (
    id              INTEGER PRIMARY KEY,
    kind            TEXT    NOT NULL CHECK (kind IN ('group', 'relay')),
    slug            TEXT    NOT NULL UNIQUE,   -- immutable
    ap_id           TEXT    NOT NULL UNIQUE,   -- https://domain/v/{slug} or /relay
    name            TEXT    NOT NULL,
    summary         TEXT    NOT NULL DEFAULT '',
    category        TEXT,
    legal_form      TEXT    CHECK (legal_form IS NULL OR legal_form IN ('ev', 'nev')),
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

INSERT INTO actor_new (id, kind, slug, ap_id, name, summary, category, register_nr, website, street, postal_code, locality, lat, lon, osm_ref, status, private_key_pem, public_key_pem, created_at, updated_at)
SELECT id, kind, slug, ap_id, name, summary, category, register_nr, website, street, postal_code, locality, lat, lon, osm_ref, status, private_key_pem, public_key_pem, created_at, updated_at
FROM actor;

DROP TABLE actor;
ALTER TABLE actor_new RENAME TO actor;

-- Index of spec §5.3: actor(kind, status, category)
CREATE INDEX actor_kind_status_category_idx ON actor (kind, status, category);

PRAGMA foreign_keys=ON;

ALTER TABLE instance ADD COLUMN default_timezone TEXT NOT NULL DEFAULT 'Europe/Berlin';
