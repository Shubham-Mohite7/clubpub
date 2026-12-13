-- Migration 3, receive pipeline and delivery metadata (spec §5.3 revision 3):
-- new tables `remote_actor`, `received_activity`, `inbox_queue`, `domain_block`
-- (table only, no admin code yet); `follower` gains `inbox` and `shared_inbox`
-- (the UNIQUE (local_actor_id, remote_actor_id) already exists from migration 1,
-- so no table rebuild is needed, only ADD COLUMN); `delivery_job` gains
-- `activity_id` and `host` (lowercased host of `inbox_url`).
-- All new columns are nullable, so ALTER TABLE ADD COLUMN works inside a
-- transaction and existing rows keep NULL.

-- Cache of remote actors, filled when the federation library fetches an actor
-- (spec §5.5.4, §5.13: purged 30 days after last_used_at).
CREATE TABLE remote_actor (
    id                 TEXT PRIMARY KEY,  -- actor URI
    kind               TEXT NOT NULL,     -- Person, Application, Group, ...
    preferred_username TEXT,
    name               TEXT,
    inbox              TEXT NOT NULL,
    shared_inbox       TEXT,
    public_key_id      TEXT,
    public_key_pem     TEXT,
    fetched_at         TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    last_used_at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- Received activity ids for duplicate detection (spec §5.5.4 step 7),
-- kept 7 days (§5.13).
CREATE TABLE received_activity (
    activity_id TEXT PRIMARY KEY,
    received_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- Persistent inbound queue (spec §5.5.4 step 8, ADR 0010), kept 7 days.
CREATE TABLE inbox_queue (
    id              INTEGER PRIMARY KEY,
    activity_json   TEXT NOT NULL,
    target_actor_id INTEGER REFERENCES actor (id) ON DELETE CASCADE,  -- NULL = shared inbox
    received_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    attempts        INTEGER NOT NULL DEFAULT 0,
    next_attempt_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    status          TEXT NOT NULL DEFAULT 'pending'
                            CHECK (status IN ('pending', 'done', 'failed')),
    last_error      TEXT
);

CREATE INDEX inbox_queue_due_idx ON inbox_queue (status, next_attempt_at);

-- Blocked domains (spec §5.11.5); admin code comes with the moderation
-- feature, the table is created now. `created_by` references `account`
-- with ON DELETE SET NULL once that table exists (§5.3).
CREATE TABLE domain_block (
    domain      TEXT PRIMARY KEY,
    reason      TEXT,                  -- internal
    public_note TEXT,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    created_by  TEXT
);

-- Followers: inbox URLs of the remote actor (spec §5.3, §5.6 bundling).
ALTER TABLE follower ADD COLUMN inbox TEXT;
ALTER TABLE follower ADD COLUMN shared_inbox TEXT;

-- Index of spec §5.3.
CREATE INDEX follower_remote_actor_idx ON follower (remote_actor_id);

-- Delivery jobs: which activity is delivered and to which host (spec §5.3,
-- §5.6: 2 concurrent deliveries per host).
ALTER TABLE delivery_job ADD COLUMN activity_id TEXT;
ALTER TABLE delivery_job ADD COLUMN host TEXT;  -- lowercased host of inbox_url
