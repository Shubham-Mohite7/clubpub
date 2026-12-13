# ClubPub

**Clubs in the Fediverse** – a headless ActivityPub **backend** for clubs
(German *Vereine*), starting in the Saarland.

Every club is an ActivityPub `Group` actor with its own inbox and outbox.
Users of Mastodon, Mobilizon and other Fediverse services can follow clubs and
see their events and announcements. The backend serves AS2, feeds (`.ics`,
`.rss`, `.geojson`) and a JSON API; the **web interface is a separate project**
(ADR 0009) that talks to the API – browsers opening an actor URL get a `303`
redirect to it.

> **Status:** scaffold. Health endpoint, database schema, WebFinger, NodeInfo
> and the club actor endpoints exist; features are built following
> [`docs/tasks.md`](docs/tasks.md).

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
| Web | [axum](https://github.com/tokio-rs/axum) 0.7, library crate + binary (ADR 0009) |
| ActivityPub | [activitypub_federation](https://github.com/LemmyNet/activitypub-federation-rust) 0.6 (Lemmy) |
| Database | SQLite (WAL) via [sqlx](https://github.com/launchbadge/sqlx), migrations in `migrations/` |
| Delivery | own persistent queue in SQLite with retries (ADR 0004) |
| API | JSON under `/api/v1` with generated OpenAPI document (§5.10) |
| Web UI | separate repository (ADR 0009): reference UI is static HTML/CSS/JS with [MapLibre GL JS](https://maplibre.org/) and a self-hosted [PMTiles](https://protomaps.com/) file for the Saarland |
| Shipping | one static binary (musl), no embedded files |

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
federation over `http`). The `[web]` section in the configuration points
browser redirects and `url` fields of AS2 objects at your web UI.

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

### Docker

```bash
docker build -t clubpub .
```

```bash
docker run --rm -p 8080:8080 -v "$PWD/data:/data" -v "$PWD/config.toml:/config.toml:ro" clubpub
```

Inside the container, set `listen = "0.0.0.0:8080"` and `data_dir = "/data"`.

## Running behind Caddy

TLS is handled by a reverse proxy (spec §5.7). The proxy routes the backend
paths to ClubPub and everything else to the web UI files (spec §5.7.4).
Example `Caddyfile`:

```
vereine.example {
    @backend path /healthz /.well-known/* /nodeinfo/* /api/* /inbox /relay /relay/* /v/* /e/* /n/* /karte.geojson /termine.ics /termine.rss
    handle @backend {
        reverse_proxy 127.0.0.1:8080
    }
    handle {
        root * /srv/clubpub-web
        try_files {path} {path}.html /index.html
        file_server
    }
}
```

A complete installation guide (target: under 15 minutes, AC-10) will follow
in `docs/install.md`.

## Licence

[AGPL-3.0-only](LICENSE). The licence review of the dependencies (including
`activitypub_federation`, also AGPL-3.0) is in
[ADR 0003](docs/adr/0003-license-agpl.md). Map data © OpenStreetMap contributors (ODbL).
