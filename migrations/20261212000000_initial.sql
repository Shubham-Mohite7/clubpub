-- ClubPub – first schema (spec §5.3, ADR 0005)
-- Timestamps as RFC 3339 text in UTC.

-- Instance metadata, exactly one row.
CREATE TABLE instance (
    id          INTEGER PRIMARY KEY CHECK (id = 1),
    domain      TEXT    NOT NULL,
    name        TEXT    NOT NULL DEFAULT 'ClubPub',
    description TEXT    NOT NULL DEFAULT '',
    created_at  TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- Local actors: clubs (Group) and the relay actor (spec §5.2, §5.4).
CREATE TABLE actor (
    id              INTEGER PRIMARY KEY,
    kind            TEXT    NOT NULL CHECK (kind IN ('group', 'relay')),
    slug            TEXT    NOT NULL UNIQUE,   -- immutable
    ap_id           TEXT    NOT NULL UNIQUE,   -- https://domain/v/{slug} or /relay
    name            TEXT    NOT NULL,
    summary         TEXT    NOT NULL DEFAULT '',
    category        TEXT,
    register_nr     TEXT,
    website         TEXT,
    street          TEXT,
    postal_code     TEXT,
    locality        TEXT,
    lat             REAL,
    lon             REAL,
    osm_ref         TEXT,
    status          TEXT    NOT NULL DEFAULT 'pending'
                            CHECK (status IN ('pending', 'active', 'suspended')),
    private_key_pem TEXT    NOT NULL,
    public_key_pem  TEXT    NOT NULL,
    created_at      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated_at      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE INDEX actor_status_idx ON actor (kind, status);

-- Events (Event per FEP-8a8e, spec §5.4).
CREATE TABLE event (
    uuid          TEXT    PRIMARY KEY,
    actor_id      INTEGER NOT NULL REFERENCES actor (id) ON DELETE CASCADE,
    name          TEXT    NOT NULL,
    content       TEXT    NOT NULL DEFAULT '',
    start_time    TEXT    NOT NULL,
    end_time      TEXT,
    timezone      TEXT    NOT NULL DEFAULT 'Europe/Berlin',
    all_day       INTEGER NOT NULL DEFAULT 0 CHECK (all_day IN (0, 1)),
    status        TEXT    NOT NULL DEFAULT 'scheduled'
                          CHECK (status IN ('scheduled', 'cancelled', 'postponed')),
    location_name TEXT,
    street        TEXT,
    postal_code   TEXT,
    locality      TEXT,
    lat           REAL,
    lon           REAL,
    published     TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated       TEXT,
    deleted       TEXT    -- set = tombstone (spec §5.6)
);

CREATE INDEX event_actor_idx ON event (actor_id);
CREATE INDEX event_start_idx ON event (start_time) WHERE deleted IS NULL;

-- Followers of local actors (spec §5.5). remote_actor_id is the actor URI;
-- deliberately without a foreign key to the remote_actor cache (ADR 0005).
CREATE TABLE follower (
    id                 INTEGER PRIMARY KEY,
    local_actor_id     INTEGER NOT NULL REFERENCES actor (id) ON DELETE CASCADE,
    remote_actor_id    TEXT    NOT NULL,
    follow_activity_id TEXT    NOT NULL,
    created_at         TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    UNIQUE (local_actor_id, remote_actor_id)
);

-- Persistent delivery queue (spec §5.6, ADR 0004).
CREATE TABLE delivery_job (
    id              INTEGER PRIMARY KEY,
    actor_id        INTEGER NOT NULL REFERENCES actor (id) ON DELETE CASCADE,
    inbox_url       TEXT    NOT NULL,
    payload         TEXT    NOT NULL,   -- finished activity as JSON
    attempts        INTEGER NOT NULL DEFAULT 0,
    next_attempt_at TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    status          TEXT    NOT NULL DEFAULT 'pending'
                            CHECK (status IN ('pending', 'done', 'failed')),
    last_error      TEXT,
    created_at      TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE INDEX delivery_job_due_idx ON delivery_job (status, next_attempt_at);
