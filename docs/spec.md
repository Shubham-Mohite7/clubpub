# ClubPub – Clubs in the Fediverse: Tech Stack and MVP Specification

Last updated: 2026-12-13 · Author: Andreas

> This document is the **single source of truth** for ClubPub.
> Code, tests and ADRs refer to its sections (`§5.5` etc.).
> Imported from the Claude Docs document "Vereine im Fediverse: Tech-Stack und
> MVP-Spezifikation"; from now on changes are made only here and recorded in §0.2.

Terminology: a *club* is a German *Verein* (registered association). User-facing
terms in the web interface stay German; route names such as `/karte.geojson`
(map) and `/termine.ics` (events) are defined in §5.2.

## 0. About this document

### 0.1 Markers

- **[Spec]** = W3C ActivityPub / Activity Streams 2.0 (normative).
- **[Conv]** = Mastodon or Mobilizon convention (not part of the W3C
  specification, but required for interoperability).

### 0.2 Change log

| Date       | Section | Change |
|------------|---------|--------|
| 2026-12-12 | all     | Imported from the Claude Docs document, sections numbered, acceptance criteria given IDs. |
| 2026-12-12 | §0.3    | Open questions added (Q-01 to Q-04). |
| 2026-12-12 | §2.2    | axum 0.7 (required by `activitypub_federation` 0.6.6); tile file is not embedded. |
| 2026-12-12 | §5.2    | Added `GET /healthz`, `/static/…`, `/tiles/saarland.pmtiles`; content negotiation specified per AP §3.2. |
| 2026-12-12 | §5.3    | Table and column names in English; new tables `instance` and `received_activity`; `actor` covers clubs and the relay; `delivery_job` stores the signing actor and the last error. |
| 2026-12-12 | §5.5    | HTTP Signatures and Digest marked as conventions. |
| 2026-12-12 | §5.7    | Configuration fields specified, `debug` for development. |
| 2026-12-13 | all     | Translated to English; markers [Konv] → [Conv]; acceptance criteria renamed AK-xx → AC-xx. |
| 2026-12-13 | §0.3    | Q-01 decided: RSVPs stay in Phase 2. |
| 2026-12-13 | §5.2, §5.3 | F-01 slice 1: WebFinger answers JRD with `subject` and a `self` link (`application/activity+json`) for active actors, 404 for unknown/pending/suspended and foreign domains, relay resolvable; `followers`/`following` answer an `OrderedCollection` (`@context`, `type`, `id`, `totalItems` only) as `application/activity+json`; NodeInfo 2.1 document fields fixed (software `clubpub`, binary version, `protocols: ["activitypub"]`, `openRegistrations: false`, `usage.users.total` = active clubs); RSA 2048 key pair (PEM) is generated when an actor is created. |

### 0.3 Open questions

- **Q-01 RSVPs in the MVP?** *Decided 2026-12-13:* No. The project brief says
  "Mastodon and Mobilizon users can follow clubs and RSVP to events"; RSVPs
  (`Join`, capacity limit, waiting list) remain Phase 2 as in §4. In the MVP,
  `joinMode: external` applies (§5.4).
- **Q-02 Trademark search** for "ClubPub" at DPMA and EUIPO is pending (§1).
- **Q-03 Deferring servers** with persistent failures (§5.6): threshold and
  duration are still to be defined.
- **Q-04 Filter parameters** for map and list (§4 F-04, §5.2 `/karte.geojson`):
  names and format of the parameters for category, place and date must be
  defined before AC-07 can be tested completely.

## 1. Summary

The decision is **Rust**: a single binary based on axum and
`activitypub_federation` (Lemmy), with SQLite, server-side rendered templates
and MapLibre for the map. The protocol part (signatures, WebFinger, inbox) comes
ready-made, and the compiler catches many errors when processing foreign
Fediverse data.

Performance was not the deciding factor. With a few thousand clubs the load is
small. Go would have been equally viable; Rust fits the existing experience
better and comes with the more complete ActivityPub library.

**Name:** The software is called **ClubPub** ("Pub" for ActivityPub and the
club's local pub). A trademark search at DPMA and EUIPO is still pending.

## 2. Stack

### 2.1 Stack comparison

| Criterion | Go | Rust | Elixir | TypeScript |
|---|---|---|---|---|
| ActivityPub library | superseriousbusiness/activity (go-fed fork maintained by GoToSocial, last commit Jan 2026); GoActivityPub (NLnet-funded since Oct 2025) | `activitypub_federation` 0.6.6 by Lemmy: signatures, WebFinger, inbox, delivery queue with retries, for axum and actix | None standalone; code lives inside Mobilizon and Akkoma | Fedify: the most complete framework |
| HTTP Signatures | superseriousbusiness/httpsig (draft-cavage) | Included in the library | Inside each project | Included in Fedify |
| Reference project | GoToSocial (SQLite or Postgres, 250–350 MiB RAM) | Lemmy | Mobilizon, Akkoma | Hollo, Ghost |
| Delivery | One static binary, even without a C compiler using pure-Go SQLite | One binary, long compile times | Erlang release, runtime required | Node, Deno or Bun plus dependencies |
| Onboarding and third-party contributions | Easy to learn, many developers | Steep learning curve | Small community | Very easy |
| Fits the requirements | Yes | Yes, but more effort | Partly | No (Node excluded) |

**Decision:** Rust (2026-12-12), because the experience exists and
`activitypub_federation` provides the protocol part ready-made. Go remains in
the comparison as rationale.

### 2.2 Rust stack

- **Web:** axum 0.7 with `activitypub_federation` 0.6.x for signatures,
  WebFinger and inbox processing. The library depends on axum 0.7; moving to
  axum 0.8 only with a stable library version that supports it. Library
  licence: AGPL-3.0, checked in ADR 0003.
- **Objects:** Own serde structs for Group, Event (FEP-8a8e plus Mobilizon
  fields) and Note; parse leniently on receipt (`#[serde(default)]`, ignore
  unknown fields).
- **Delivery:** The library's queue keeps jobs in memory. For the MVP, use an
  own table `delivery_job` (§5.3) in SQLite instead and send via
  `SendActivityTask`, so nothing is lost on restart.
- **Database:** SQLite in WAL mode via sqlx (compile-time checked queries),
  Postgres optional later.
- **Frontend:** server-side templates (e.g. askama), little JavaScript, no SPA build.
- **Map:** MapLibre GL JS with a self-hosted PMTiles file covering only the
  Saarland, no tile server required.
- **Delivery format:** one static binary (musl), templates and static files
  (CSS, JS, MapLibre) embedded. The tile file (`saarland.pmtiles`, several
  hundred MB) is excluded: it lives in the data directory, is served with HTTP
  range requests and backed up separately (§5.7).

## 3. Performance

Load does not come from page views but from distribution to other servers and
from signatures. Both are easily manageable at this size.

- **Distribution:** An event of a club with 500 followers on 100 servers means
  about 100 signed POST requests thanks to `sharedInbox`, not 500. With a few
  thousand clubs and a few events per week, that is a few requests per minute.
- **Signatures:** One RSA signature per outgoing request; per incoming request
  one verification plus a cached fetch of the remote key. That takes milliseconds.
- **Real bottlenecks:** slow or dead remote servers. Hence asynchronous delivery
  with timeouts, exponential backoff and giving up after a few days.
- **SQLite:** A single writer is enough as long as writes are short. WAL mode
  allows concurrent reads.

The figures are estimates, not measurements. A load test belongs in the pilot.

## 4. MVP and later features

| Feature | MVP | Phase 2 | Phase 3 |
|---|---|---|---|
| F-01 Club as Group actor, followable from Mastodon and Mobilizon | Yes | | |
| F-02 Events (Event per FEP-8a8e, Mobilizon-compatible) | Yes | | |
| F-03 Announcements (Note) | Yes | | |
| F-04 Map and list with filters (category, place, date) | Yes | | |
| F-05 iCal and RSS feed per club and global | Yes | | |
| F-06 Inbox for mentions and replies | Yes | | |
| F-07 Club registration with self-declaration, approval by admin | Yes | | |
| F-08 Moderation: report, suspend, block servers | Yes | | |
| F-09 Relay actor for Mobilizon instances | Yes | | |
| RSVP via Join, capacity limit, waiting list (TentativeAccept) | | Yes | |
| RSVP from Mastodon via poll, web form without account | | Yes | |
| Postcode verification, check mark on the map | | Yes | |
| Foreign clubs (Mobilizon groups) on the map | | Yes | |
| Email reminders | | Yes | |
| Multiple board members per club with roles | | Yes | |
| Own domain per club | | | Yes |
| Account migration (Move), export | | | Yes |
| Postgres as an option, multiple regions | | | Yes |
| RFC 9421 signatures | | | Yes, once Mastodon uses them for outgoing requests |

## 5. MVP specification

The MVP is a single server for one region. Clubs publish events and
announcements that appear on a map and are federated into the Fediverse.

### 5.1 Roles

- **Instance admin:** approves clubs, moderates, blocks servers.
- **Club account:** one login per club (email plus password, Argon2id).
  People are not actors.
- **Visitor:** sees map, clubs and events without an account.
- **Fediverse user:** follows, mentions, replies from Mastodon, Mobilizon etc.

### 5.2 URL scheme

| Path | Purpose |
|---|---|
| `GET /healthz` | Health check for reverse proxy and container: `200 OK`, body `ok`, checks the database connection |
| `GET /.well-known/webfinger` | Resolve `acct:slug@domain` to the actor's ap_id, RFC 7033 [Conv]. JRD (`application/jrd+json`) with `subject` and a `self` link of type `application/activity+json`; the relay (slug `relay`) is resolvable too; 404 for unknown, pending or suspended actors and foreign domains, 400 for a malformed `resource` |
| `GET /.well-known/nodeinfo`, `/nodeinfo/2.1` | Software info [Conv]. The 2.1 document: software name `clubpub`, version of the binary, `protocols: ["activitypub"]`, `openRegistrations: false`, `usage.users.total` = number of active clubs |
| `GET /v/{slug}` | Club: HTML or AS2 JSON via content negotiation (see below); 404 unless the club is `active` |
| `POST /v/{slug}/inbox` | Club inbox [Spec] |
| `GET /v/{slug}/outbox` | Outbox as `OrderedCollection`, paged [Spec] |
| `GET /v/{slug}/followers`, `/following` | `OrderedCollection` (`@context`, `type`, `id`, `totalItems` only, no list – privacy) as `application/activity+json`; `following` is always 0; 404 unless the club is `active` |
| `POST /inbox` | Shared inbox [Spec 7.1.3] |
| `GET /relay`, `POST /relay/inbox` | Relay actor for Mobilizon instances [Conv] |
| `GET /e/{uuid}`, `GET /n/{uuid}` | Event or announcement, HTML or AS2 |
| `GET /v/{slug}.ics`, `/v/{slug}.rss`, `/termine.ics` | Feeds |
| `GET /karte.geojson` | Clubs and upcoming events for the map |
| `GET /` | Home page with map and list |
| `GET /static/{path}` | Embedded static files (CSS, JS, MapLibre GL JS, pmtiles.js) |
| `GET /tiles/saarland.pmtiles` | Tile file from the data directory, with HTTP range support |

**Content negotiation [Spec 3.2]:** If the `Accept` header contains
`application/ld+json; profile="https://www.w3.org/ns/activitystreams"` or
`application/activity+json`, the AS2 object is served with
`Content-Type: application/activity+json`, otherwise HTML. This applies to
`/v/{slug}`, `/e/{uuid}`, `/n/{uuid}` and `/relay`.

### 5.3 Data model (SQLite)

Table and column names are English. Timestamps as RFC 3339 text in UTC.

| Table | Key fields | Migration |
|---|---|---|
| `instance` | id (always 1), domain, name, description, created_at | 1 |
| `actor` | id, kind (`group` = club, `relay`), slug (immutable), ap_id, name, summary, category, register_nr, website, street, postal_code, locality, lat, lon, osm_ref, status (pending, active, suspended), private_key_pem, public_key_pem, created_at, updated_at | 1 |
| `event` | uuid, actor_id, name, content, start_time, end_time, timezone, all_day, status (scheduled, cancelled, postponed), location_name, street, postal_code, locality, lat, lon, published, updated, deleted | 1 |
| `follower` | id, local_actor_id (club or relay), remote_actor_id (URI), follow_activity_id, created_at | 1 |
| `delivery_job` | id, actor_id (signing actor), inbox_url, payload, attempts, next_attempt_at, status (pending, done, failed), last_error, created_at | 1 |
| `account` | id, actor_id, email, pw_hash, is_admin | later |
| `note` | uuid, actor_id, content, in_reply_to, published, deleted | later |
| `remote_actor` | id (URI), inbox, shared_inbox, public_key_pem, fetched_at | later |
| `inbox_item` | activity_id (unique), actor_id, kind, remote_actor, object_json, read | later |
| `received_activity` | activity_id (unique), received_at – duplicate detection (§5.5) | later |
| `report`, `domain_block` | Moderation | later |

Mapping to the former German names: `vereine` → `actor` (kind `group`),
`konten` → `account`, `termine` → `event`, `mitteilungen` → `note`,
`remote_actors` → `remote_actor`, `follower` → `follower`, `posteingang` →
`inbox_item`, `zustellungen` → `delivery_job`, `meldungen` → `report`,
`domain_blocks` → `domain_block`.

When an actor is created, an RSA 2048 key pair in PEM format (PKCS#8
private key, SPKI public key) is generated and stored in `private_key_pem` /
`public_key_pem`; it is used for HTTP Signatures (§5.5) [Conv]. The `ap_id`
of a club is `{base_url}/v/{slug}`, of the relay `{base_url}/relay`.

### 5.4 Outgoing objects

**Club** (abridged):

```json
{
  "@context": ["https://www.w3.org/ns/activitystreams", "https://w3id.org/security/v1"],
  "type": "Group",
  "id": "https://vereine.example/v/tv-musterdorf",
  "preferredUsername": "tv-musterdorf",
  "name": "TV Musterdorf 1890 e.V.",
  "summary": "<p>Turnen, Handball, Kinderturnen</p>",
  "inbox": "https://vereine.example/v/tv-musterdorf/inbox",
  "outbox": "https://vereine.example/v/tv-musterdorf/outbox",
  "followers": "https://vereine.example/v/tv-musterdorf/followers",
  "endpoints": { "sharedInbox": "https://vereine.example/inbox" },
  "location": { "type": "Place", "name": "Turnhalle Musterdorf", "latitude": 49.23, "longitude": 7.0 },
  "publicKey": { "id": "https://vereine.example/v/tv-musterdorf#main-key", "owner": "https://vereine.example/v/tv-musterdorf", "publicKeyPem": "..." }
}
```

**Event:** `type: Event` with `name`, `startTime`, `endTime`, `timezone`,
`content`, `attributedTo` = club, `location` as `Place` with `address`
(`PostalAddress`) and coordinates, `joinMode: external` with
`externalParticipationUrl` pointing to the own event page (no RSVPs via
federation in the MVP). Addressing `to: Public`, `cc: followers`. Date and
place are additionally included in `content`, because Mastodon shows only the
title and link. No attachments of type `Image` (breaks Mobilizon); banners
later, only after testing.

### 5.5 Incoming activities

| Activity | Target | Behaviour |
|---|---|---|
| `Follow` | Club | Automatic `Accept`, store follower [Spec 7.5] |
| `Follow` | Relay | `Accept`; afterwards every public new or updated event via `Announce` to the relay follower [Conv] |
| `Undo{Follow}` | Club, relay | Remove follower |
| `Create{Note}` with mention or `inReplyTo` to an own object | Club | Into the club inbox |
| `Like`, `Announce` | Own object | Increment counter |
| `Update{Person/Group/Service}` | – | Update cached actor |
| `Delete` (object or actor) | – | Delete stored data of the sender |
| `Flag` | Club or object | Into the moderation list |
| anything else | – | Accept with 202 and discard |

**Always on receipt:** verify the signature (HTTP Signatures per
draft-cavage-http-signatures-12, rsa-sha256 [Conv]); the keyId owner must match
the activity's `actor`; verify the `Digest` header [Conv]; `Date` within a
narrow time window; apply the domain block list; discard duplicates by `id`;
then respond `202 Accepted` and process asynchronously.

Note: ActivityPub itself does not prescribe an authentication mechanism
[Spec B.1]. HTTP Signatures are a Mastodon convention without which federation
with Mastodon and Mobilizon is impossible. Outgoing deliveries (§5.6) are
signed the same way [Conv].

### 5.6 Delivery

- Bundle target inboxes via `sharedInbox`, otherwise the individual inbox.
- Every delivery signed, timeout 10 s, backoff over roughly 3 days, then give
  up; defer servers with persistent failures.
- `Update{Event}` on change, `Delete` with `Tombstone` on deletion,
  `Delete{Group}` when a club is deleted.

### 5.7 Operations

- One binary, one configuration file (domain, data path, optional SMTP, admin
  email), one SQLite file; TLS via a reverse proxy such as Caddy.
  Configuration in TOML: `domain`, `listen` (address and port), `data_dir`
  (contains `clubpub.sqlite` and `saarland.pmtiles`), `admin_email`, optional
  `[smtp]` (host, port, username, password, from) and `debug` (default
  `false`; allows federation over `http` and with `localhost`, development
  only). `domain` is a plain host name without scheme and port. Path via
  command-line argument, default `config.toml`.
- Backup: SQLite online backup into a file, plus the tile file.
- Privacy: no tracking, no external scripts, IP logs kept at most 7 days.

### 5.8 Acceptance criteria

- **AC-01** A Mastodon account finds `@tv-musterdorf@vereine.example` via search and can follow it.
- **AC-02** A new event appears in the follower's Mastodon timeline within one
  minute, with date and place in the text.
- **AC-03** A Mobilizon instance follows the relay and lists the event publicly.
- **AC-04** A Mobilizon user follows a club and sees its events.
- **AC-05** A reply from Mastodon lands in the club's inbox.
- **AC-06** Updating and deleting an event reaches Mastodon and Mobilizon.
- **AC-07** The map shows all active clubs and upcoming events, filterable by
  category and date.
- **AC-08** The iCal feed can be subscribed to in a calendar.
- **AC-09** Unsigned or incorrectly signed requests to the inbox are rejected with 401.
- **AC-10** Installation on a fresh server with binary, configuration file and
  Caddy in under 15 minutes.

## 6. Sources

- [GoToSocial documentation](https://docs.gotosocial.org/en/)
- [superseriousbusiness/activity](https://codeberg.org/superseriousbusiness/activity)
- [superseriousbusiness/httpsig](https://pkg.go.dev/code.superseriousbusiness.org/httpsig)
- [GoActivityPub at NLnet](https://nlnet.nl/project/GoActivityPub/)
- [activitypub_federation (Rust)](https://docs.rs/activitypub_federation)
- [Mobilizon ActivityPub documentation](https://docs.mobilizon.org/5.%20Interoperability/1.activity_pub/)
- [FEP-8a8e](https://fediverse.codeberg.page/fep/fep/8a8e/)
- [W3C ActivityPub](https://www.w3.org/TR/activitypub/)
- [Predecessor report: Saarland in the Fediverse](https://claude.ai/artifact/XjUDgw7pJtXAysop9TRNF2)
