# 0006 – Embedded static files, external tile file

- Status: Partly superseded by 0009 (static files and map move to the web UI project)
- Date: 2026-12-12
- Spec: §2.2, §5.2, §5.7

## Context

The spec requires one binary with embedded templates and static files, no
external scripts (§5.7) and a self-hosted PMTiles file for the Saarland. Such a
file is several hundred MB and is updated independently of the software.

## Decision

- Templates: askama, compiled into the binary.
- `static/` is embedded via `rust-embed` and served under `/static/…`. It holds
  own CSS/JS plus, under `static/vendor/`, MapLibre GL JS and pmtiles.js at
  pinned versions. They are fetched from the npm registry with
  `scripts/fetch-vendor.sh` and committed, not loaded from a CDN.
- The tile file lives as `saarland.pmtiles` in `data_dir`, is not embedded and
  is served under `/tiles/saarland.pmtiles` with HTTP range support
  (`tower-http::services::ServeFile`). The repository only contains a
  placeholder with instructions for producing it (e.g. `pmtiles extract` from a
  Protomaps build with the Saarland bounding box).

## Consequences

- The binary stays small; map updates need no release.
- Backups cover the SQLite file and the tile file (§5.7).
- Without the tile file the map shows only an empty background; list and feeds
  keep working.
