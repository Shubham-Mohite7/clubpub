# ClubPub

**Clubs in the Fediverse** – an ActivityPub platform for clubs (German
*Vereine*), starting in the Saarland.

Every club is an ActivityPub `Group` actor with its own inbox and outbox.
Users of Mastodon, Mobilizon and other Fediverse services can follow clubs and
see their events and announcements; a map shows all clubs and upcoming events
in the region.

> **Status:** scaffold. A health endpoint, the database schema and a WebFinger
> stub exist; features are built following [`docs/tasks.md`](docs/tasks.md).

## Goal

- Clubs publish events (`Event`, FEP-8a8e, Mobilizon-compatible) and
  announcements (`Note`) that are federated into the Fediverse.
- Strictly follows the [W3C ActivityPub specification](https://www.w3.org/TR/activitypub/);
  Mastodon and Mobilizon conventions (HTTP Signatures, WebFinger, NodeInfo,
  relay) are explicitly marked as such.
- Easy to operate: one binary, one configuration file, one SQLite file.
- Privacy: no tracking, no external scripts.

The full specification is in [`docs/spec.md`](docs/spec.md) – it is the single
source of truth. Architecture decisions: [`docs/adr/`](docs/adr/).

## Stack

| Area | Choice |
|---|---|
| Language | Rust (edition 2021) |
| Web | [axum](https://github.com/tokio-rs/axum) 0.7 |
| ActivityPub | [activitypub_federation](https://github.com/LemmyNet/activitypub-federation-rust) 0.6 (Lemmy) |
| Database | SQLite (WAL) via [sqlx](https://github.com/launchbadge/sqlx), migrations in `migrations/` |
| Delivery | own persistent queue in SQLite with retries (ADR 0004) |
| Templates | [askama](https://github.com/askama-rs/askama), server-side, no SPA |
| Map | [MapLibre GL JS](https://maplibre.org/) + self-hosted [PMTiles](https://protomaps.com/) file for the Saarland |
| Shipping | one static binary (musl), templates and static files embedded |

## Quickstart

Requirement: current stable Rust (`rustup`).

```bash
git clone https://github.com/viberfasend/clubpub.git
cd clubpub
cp config.example.toml config.toml   # adjust domain, listen, data_dir
cargo run -- config.toml
```

Then:

```bash
curl http://127.0.0.1:8080/healthz
```

For local development against other instances set `debug = true` (allows
federation over `http`). The map needs a tile file in the data directory, see
[`static/tiles/README.md`](static/tiles/README.md).

### Development

```bash
cargo fmt --all
```

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
cargo test
```

Show open acceptance criteria (spec §5.8):

```bash
cargo test --test acceptance -- --ignored
```

Workflow: **spec first, then test, then code** – see [`CLAUDE.md`](CLAUDE.md).
The repository language is English; the web interface is German (ADR 0008).

MapLibre GL JS and pmtiles.js are versioned in `static/vendor/` and updated with
`scripts/fetch-vendor.sh`.

### Docker

```bash
docker build -t clubpub .
```

```bash
docker run --rm -p 8080:8080 -v "$PWD/data:/data" -v "$PWD/config.toml:/config.toml:ro" clubpub
```

Inside the container, set `listen = "0.0.0.0:8080"` and `data_dir = "/data"`.

## Running behind Caddy

TLS is handled by a reverse proxy (spec §5.7). Example `Caddyfile`:

```
vereine.example {
    reverse_proxy 127.0.0.1:8080
}
```

A complete installation guide (target: under 15 minutes, AC-10) will follow.

## Licence

[AGPL-3.0-only](LICENSE). The licence review of the dependencies (including
`activitypub_federation`, also AGPL-3.0) is in
[ADR 0003](docs/adr/0003-license-agpl.md). Map data © OpenStreetMap contributors (ODbL).
