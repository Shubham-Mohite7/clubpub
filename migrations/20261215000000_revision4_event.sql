-- no-transaction
-- Migration 4, event part (spec §5.3 revision 4): `event` gains `category`
-- (NULL = the club's, §5.9.6), `previous_start_time` (postponing, FEP-8a8e),
-- `federate_after` (coalescing, §5.11.3), `sequence` (default 0),
-- `likes_count`, `announces_count` (default 0), and the CHECK
-- `end_time IS NULL OR end_time >= start_time`.
--
-- SQLite cannot add a CHECK constraint with ALTER TABLE, so the table is
-- rebuilt (create new, copy, drop, rename, recreate the indexes). Foreign
-- keys must be off during the rebuild, and PRAGMA foreign_keys is a no-op
-- inside a transaction, hence "-- no-transaction" on the first line.

PRAGMA foreign_keys=OFF;

CREATE TABLE event_new (
    uuid                 TEXT PRIMARY KEY,
    actor_id             INTEGER NOT NULL REFERENCES actor (id) ON DELETE CASCADE,
    name                 TEXT NOT NULL,
    content              TEXT NOT NULL DEFAULT '',
    category             TEXT,                 -- NULL = the club's (§5.9.6 slug)
    start_time           TEXT NOT NULL,
    end_time             TEXT,
    previous_start_time  TEXT,                 -- set on the first postponement (FEP-8a8e)
    federate_after       TEXT,                 -- coalescing of Update{Event} (§5.11.3)
    timezone             TEXT NOT NULL DEFAULT 'Europe/Berlin',
    all_day              INTEGER NOT NULL DEFAULT 0 CHECK (all_day IN (0, 1)),
    status               TEXT NOT NULL DEFAULT 'scheduled'
                               CHECK (status IN ('scheduled', 'cancelled', 'postponed')),
    location_name        TEXT,
    street               TEXT,
    postal_code          TEXT,
    locality             TEXT,
    lat                  REAL,
    lon                  REAL,
    sequence             INTEGER NOT NULL DEFAULT 0,
    likes_count          INTEGER NOT NULL DEFAULT 0,
    announces_count      INTEGER NOT NULL DEFAULT 0,
    published            TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated              TEXT,
    deleted              TEXT,                 -- set = tombstone (spec §5.6), kept 90 days
    CHECK (end_time IS NULL OR end_time >= start_time)
);

INSERT INTO event_new (uuid, actor_id, name, content, start_time, end_time, timezone, all_day, status, location_name, street, postal_code, locality, lat, lon, published, updated, deleted)
SELECT uuid, actor_id, name, content, start_time, end_time, timezone, all_day, status, location_name, street, postal_code, locality, lat, lon, published, updated, deleted
FROM event;

DROP TABLE event;
ALTER TABLE event_new RENAME TO event;

-- Indexes of spec §5.3.
CREATE INDEX event_actor_start_idx ON event (actor_id, start_time) WHERE deleted IS NULL;
CREATE INDEX event_start_idx ON event (start_time) WHERE deleted IS NULL;

PRAGMA foreign_keys=ON;
