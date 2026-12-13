# ClubPub demo

A complete local setup: the ClubPub backend, a small demo web UI and
[Caddy](https://caddyserver.com/) in front, with the same routing as a real
installation ([spec §5.7.4](../docs/spec.md#574-installation-ac-10)).

```
browser ──► Caddy :80 ──┬─ /v/* /e/* /n/* /inbox /relay* /.well-known/* /nodeinfo/*
                        │  /karte.geojson /termine.ics /termine.rss /healthz  ──► ClubPub backend
                        └─ everything else ──► demo UI (static files)
```

## Start

Requirements: Docker with Compose, port 80 free.

```sh
cd demo
docker compose up -d --build      # first build takes a few minutes (release build)
docker compose run --rm seed      # six demo clubs with events and announcements
```

Open <http://localhost>. Add `?theme=light` or `?theme=dark` to force a colour
scheme (useful for screenshots); `?theme=auto` resets it.

## What to look at

- **Start page:** map of the clubs, upcoming events, club cards.
- **An event:** details and a preview of how the post appears in a Mastodon
  timeline.
- **A club:** profile, events, announcements, iCal and RSS feeds.
- **The protocol side**, with `curl`:

```sh
# WebFinger – how Mastodon finds a club
curl -s 'http://localhost/.well-known/webfinger?resource=acct:tv-musterdorf@localhost'
# The club as an ActivityPub Group
curl -s -H 'Accept: application/activity+json' http://localhost/v/tv-musterdorf
# A browser asking for the same URL is redirected to the web UI
curl -si http://localhost/v/tv-musterdorf | head -3
# The club's outbox with its events
curl -s -H 'Accept: application/activity+json' 'http://localhost/v/tv-musterdorf/outbox?page=1'
# Feeds
curl -s http://localhost/termine.ics | head -20
curl -s http://localhost/karte.geojson
```

## Pieces

| Path | What |
|---|---|
| `Dockerfile` | builds the backend (repository root) and the seed program in one image |
| `seed/` | creates demo data by using ClubPub **as a library** – the same domain functions the API calls |
| `web/` | demo UI: plain HTML, CSS and JavaScript, no build step |
| `config/clubpub.toml` | backend configuration with `debug = true` (allows `http` and `localhost`) |
| `Caddyfile` | routing of the spec without TLS |

## Limits

- **Port 80 is fixed:** with `debug = true` the backend's public URL is
  `http://localhost` without a port, and all ActivityPub ids use it.
- **No real federation:** Mastodon and Mobilizon refuse `http` and
  `localhost`. Federation needs a server with a public domain and TLS.
- **The map is a demo exception:** it loads tiles from OpenStreetMap and
  Leaflet from unpkg at runtime. The production web UI uses a self-hosted map
  without external requests (spec §2.2).
- Reset everything: `docker compose down -v`.
