# Tasks

Every task refers to its section in `docs/spec.md`. Order per task: check or
extend the spec → test (enable AC-xx from §5.8 or write a unit test) → code.
Status: `[ ]` open, `[~]` scaffold/stub exists, `[x]` done.

## 0. Scaffold

- [x] Project scaffold, licence, CI, Dockerfile – §2.2, ADR 0002–0006
- [x] Health endpoint `GET /healthz` – §5.2
- [x] First schema: `instance`, `actor`, `event`, `follower`, `delivery_job` – §5.3
- [x] WebFinger: resolve `acct:slug@domain` to active actors [Conv] – §5.2
- [ ] Automate dependency licence check (`cargo deny`) – §2.2, ADR 0003
- [ ] Resolve open questions Q-02 to Q-04 – §0.3
- [ ] Verify the Docker build and the static musl binary – §2.2, §5.7

## 1. MVP features (§4)

### F-01 Club as Group actor, followable from Mastodon and Mobilizon – §4, §5.2, §5.4, §5.5

- [x] Serialize the Group object per §5.4 (`federation::actors`) – §5.4
- [x] Generate a key pair (RSA 2048) when a club is created (`federation::actors::generate_keypair`, `db::actors::insert_club`) – §5.3, §5.5
- [x] `GET /v/{slug}` with content negotiation (HTML / AS2) – §5.2
- [x] WebFinger: resolve `acct:slug@domain` to the actor [Conv] – §5.2 → **AC-01**
- [x] NodeInfo 2.1 [Conv] – §5.2
- [~] Inbox `POST /v/{slug}/inbox` and shared inbox `POST /inbox` with
      signature verification [Conv], 401 on missing/invalid signature – §5.5 → **AC-09**
- [ ] Domain block list and duplicate detection (`received_activity`) on receipt – §5.3, §5.5
- [ ] `Follow` → automatic `Accept`, store follower; `Undo{Follow}` – §5.5 → **AC-01**, **AC-04**
- [~] Outbox as `OrderedCollection`, paged – §5.2
- [x] Followers/following with `totalItems` only (`federation::outbox`) – §5.2
- [ ] `Update{Person/Group/Service}` updates the `remote_actor` cache – §5.5
- [ ] `Delete` of a remote actor/object deletes its data – §5.5

### F-02 Events (Event per FEP-8a8e, Mobilizon-compatible) – §4, §5.4, §5.6

- [~] Event object per §5.4 (`joinMode: external`, date/place in `content`) – §5.4
- [ ] Create/update/delete events in the web interface – §5.1, §5.3
- [ ] `Create{Event}` to followers, `Update{Event}`, `Delete` with `Tombstone` – §5.6 → **AC-02**, **AC-04**, **AC-06**
- [ ] `GET /e/{uuid}` with content negotiation – §5.2
- [~] Own delivery queue: create jobs, bundle via sharedInbox, send signed,
      timeout 10 s, backoff ~3 days – §5.6, ADR 0004 → **AC-02**

### F-03 Announcements (Note) – §4, §5.3

- [ ] Table `note` (migration) – §5.3
- [ ] Create an announcement and federate it as `Create{Note}` – §5.4, §5.6
- [ ] `GET /n/{uuid}` with content negotiation – §5.2

### F-04 Map and list with filters (category, place, date) – §4, §5.2

- [~] Home page with MapLibre GL and PMTiles – §2.2, ADR 0006
- [~] `GET /karte.geojson` with active clubs and upcoming events – §5.2 → **AC-07**
- [ ] Filters by category, place, date (map and list) – §4 → **AC-07** (needs Q-04)
- [ ] Produce the Saarland tile file and verify the instructions – §2.2, ADR 0006

### F-05 iCal and RSS feed per club and global – §4, §5.2

- [~] `GET /v/{slug}.ics`, `GET /termine.ics` (RFC 5545) – §5.2 → **AC-08**
- [~] `GET /v/{slug}.rss` – §5.2

### F-06 Inbox for mentions and replies – §4, §5.5

- [ ] Table `inbox_item` (migration) – §5.3
- [ ] Store `Create{Note}` with mention or `inReplyTo` to an own object – §5.5 → **AC-05**
- [ ] Count `Like`/`Announce` – §5.5
- [ ] Inbox view in the club account – §5.1

### F-07 Club registration with self-declaration, approval by admin – §4, §5.1

- [ ] Table `account` (migration), passwords with Argon2id – §5.1, §5.3
- [ ] Registration with self-declaration, status `pending` – §5.1, §5.3
- [ ] Approval by instance admin (`active`), suspension (`suspended`) – §5.1
- [ ] Login/logout, sessions – §5.1

### F-08 Moderation: report, suspend, block servers – §4, §5.5

- [ ] Tables `report`, `domain_block` (migration) – §5.3
- [ ] Incoming `Flag` into the moderation list – §5.5
- [ ] Admin: suspend clubs, block servers – §5.1

### F-09 Relay actor for Mobilizon instances – §4, §5.2, §5.5

- [~] `GET /relay`, `POST /relay/inbox` [Conv] – §5.2
- [ ] `Follow` to relay → `Accept`; new/updated public events via `Announce` – §5.5 → **AC-03**

## 2. Operations – §5.7

- [~] Load the configuration file (TOML) – §5.7
- [ ] SQLite online backup – §5.7
- [ ] IP logs at most 7 days, no tracking – §5.7
- [ ] Installation guide with Caddy, target under 15 minutes – §5.7 → **AC-10**

## 3. Acceptance criteria → tests (§5.8)

| AC | Test in `tests/acceptance.rs` | Status |
|---|---|---|
| AC-01 | `ac01_mastodon_finds_club_via_webfinger_and_fetches_actor` (discovery: WebFinger + actor fetch, enabled); `ac01_mastodon_finds_club_via_search_and_can_follow` (Follow/Accept, ignored) | partly – discovery tested, follow ignored |
| AC-02 | `ac02_new_event_appears_within_one_minute_with_date_and_place` | ignored |
| AC-03 | `ac03_mobilizon_instance_follows_relay_and_lists_event` | ignored |
| AC-04 | `ac04_mobilizon_user_follows_club_and_sees_events` | ignored |
| AC-05 | `ac05_reply_from_mastodon_lands_in_club_inbox` | ignored |
| AC-06 | `ac06_updating_and_deleting_an_event_is_delivered` | ignored |
| AC-07 | `ac07_map_shows_active_clubs_and_upcoming_events_filterable` | ignored |
| AC-08 | `ac08_ical_feed_can_be_subscribed` | ignored |
| AC-09 | `ac09_unsigned_or_badly_signed_inbox_requests_return_401` | ignored |
| AC-10 | `ac10_installation_in_under_15_minutes` | ignored (manual check) |

## Phase 2 and 3

See §4. Not part of the MVP; RSVPs via `Join` are Phase 2 (Q-01 decided).
