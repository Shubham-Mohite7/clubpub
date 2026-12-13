# Changelog

All notable changes are listed here. The format follows [Keep a
Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic
Versioning](https://semver.org/) once released. Each release names database
migrations, configuration changes and API changes (spec §5.7.5).

## [Unreleased]

Development towards the pilot (spec §4.1).

### Added

- Clubs as ActivityPub `Group` actors: WebFinger, actor documents, followers
  and outbox collections, NodeInfo with the FEP-2677 relay link.
- Receive pipeline for the club, shared and relay inboxes: HTTP Signature
  verification, digest and date checks, domain blocks, duplicate detection and
  a persistent inbound queue.
- Follow/unfollow with automatic `Accept`; remote actor updates and deletions.
- Persistent delivery queue with signing, retry schedule over about three
  days, result classification and SSRF checks of inbox URLs.
- Events: German date/place line, Mobilizon-compatible `Event` objects,
  create, update (coalesced), cancel, postpone and delete; `GET /e/{uuid}`.
- Relay for Mobilizon instances: `Announce` by URI, backfill after a follow,
  relay outbox.
- Announcements (`Note`) and club profile updates (`Update{Group}`).
- Map data `/karte.geojson`, iCal and RSS feeds, global and per club.
- `[instance]`, `[web]` and `[limits]` configuration; startup with domain
  guard, pre-migration backup and migrations.
- Demo setup with Docker Compose, Caddy and a demo web UI (`demo/`).

### Database migrations

- `20261212000000_initial`, `20261213000000_revision2_actor`,
  `20261214000000_revision3_receive_pipeline`, `20261215000000_revision4_event`,
  `20261216000000_revision5_note`.
