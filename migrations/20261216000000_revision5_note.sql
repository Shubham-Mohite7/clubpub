-- Migration 5, note table (spec §5.3 revision 5): announcements
-- (`Note`, §5.4.4) are stored as plain text in `note`; HTML is generated
-- on output (§5.11.4). Tombstones (`deleted`) are kept 90 days (§5.3
-- retention). Index per §5.3: `note(actor_id, published) WHERE deleted IS
-- NULL`.

CREATE TABLE note (
    uuid            TEXT PRIMARY KEY,           -- immutable object id (§5.4.5)
    actor_id        INTEGER NOT NULL REFERENCES actor (id) ON DELETE CASCADE,
    content         TEXT NOT NULL DEFAULT '',   -- plain-text source (§5.11.4)
    published       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated         TEXT,
    deleted         TEXT,                     -- set = tombstone (§5.6), kept 90 days
    likes_count     INTEGER NOT NULL DEFAULT 0,
    announces_count INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX note_actor_published_idx ON note (actor_id, published) WHERE deleted IS NULL;
