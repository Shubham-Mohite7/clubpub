# ClubPub

**Vereine im Fediverse** – eine ActivityPub-Plattform für Vereine, zuerst im Saarland.

Jeder Verein ist ein ActivityPub-`Group`-Actor mit eigener Inbox und Outbox.
Nutzer von Mastodon, Mobilizon und anderen Fediverse-Diensten können Vereinen
folgen und sehen deren Termine und Mitteilungen; eine Karte zeigt alle Vereine
und kommenden Termine der Region.

> **Status:** Grundgerüst. Health-Endpoint, Datenbankschema und ein
> WebFinger-Stub sind vorhanden; die Features werden nach
> [`docs/tasks.md`](docs/tasks.md) gebaut.

## Ziel

- Vereine veröffentlichen Termine (`Event`, FEP-8a8e, Mobilizon-kompatibel)
  und Mitteilungen (`Note`), die ins Fediverse föderiert werden.
- Strikt nach der [W3C-ActivityPub-Spezifikation](https://www.w3.org/TR/activitypub/);
  Mastodon- und Mobilizon-Konventionen (HTTP Signatures, WebFinger, NodeInfo,
  Relay) sind ausdrücklich als solche gekennzeichnet.
- Einfach zu betreiben: eine Binary, eine Konfigurationsdatei, eine SQLite-Datei.
- Datenschutz: kein Tracking, keine externen Skripte.

Die vollständige Spezifikation steht in [`docs/spec.md`](docs/spec.md) – sie ist
die einzige Quelle der Wahrheit. Architekturentscheidungen: [`docs/adr/`](docs/adr/).

## Stack

| Bereich | Wahl |
|---|---|
| Sprache | Rust (Edition 2021) |
| Web | [axum](https://github.com/tokio-rs/axum) 0.7 |
| ActivityPub | [activitypub_federation](https://github.com/LemmyNet/activitypub-federation-rust) 0.6 (Lemmy) |
| Datenbank | SQLite (WAL) über [sqlx](https://github.com/launchbadge/sqlx), Migrationen in `migrations/` |
| Zustellung | eigene, persistente Queue in SQLite mit Retries (ADR 0004) |
| Templates | [askama](https://github.com/askama-rs/askama), serverseitig, kein SPA |
| Karte | [MapLibre GL JS](https://maplibre.org/) + selbst gehostete [PMTiles](https://protomaps.com/)-Datei fürs Saarland |
| Auslieferung | eine statische Binary (musl), Templates und statische Dateien eingebettet |

## Quickstart

Voraussetzung: aktuelles stabiles Rust (`rustup`).

```bash
git clone https://github.com/viberfasend/clubpub.git
cd clubpub
cp config.example.toml config.toml   # domain, listen, data_dir anpassen
cargo run -- config.toml
```

Danach:

```bash
curl http://127.0.0.1:8080/healthz
```

Für die lokale Entwicklung mit anderen Instanzen `debug = true` setzen (erlaubt
Föderation über `http`). Die Karte braucht eine Kachel-Datei im Datenverzeichnis,
siehe [`static/tiles/README.md`](static/tiles/README.md).

### Entwicklung

```bash
cargo fmt --all
```

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
cargo test
```

Offene Akzeptanzkriterien (Spec §5.8) anzeigen:

```bash
cargo test --test acceptance -- --ignored
```

Arbeitsweise: **erst Spec, dann Test, dann Code** – siehe [`CLAUDE.md`](CLAUDE.md).

MapLibre GL JS und pmtiles.js liegen versioniert in `static/vendor/` und werden
mit `scripts/fetch-vendor.sh` aktualisiert.

### Docker

```bash
docker build -t clubpub .
```

```bash
docker run --rm -p 8080:8080 -v "$PWD/data:/data" -v "$PWD/config.toml:/config.toml:ro" clubpub
```

Im Container muss `listen = "0.0.0.0:8080"` und `data_dir = "/data"` gesetzt sein.

## Betrieb hinter Caddy

TLS übernimmt ein Reverse Proxy (Spec §5.7). Beispiel-`Caddyfile`:

```
vereine.example {
    reverse_proxy 127.0.0.1:8080
}
```

Eine vollständige Installationsanleitung (Ziel: unter 15 Minuten, AK-10) folgt.

## Lizenz

[AGPL-3.0-only](LICENSE). Die Lizenzprüfung der Abhängigkeiten
(u. a. `activitypub_federation`, ebenfalls AGPL-3.0) steht in
[ADR 0003](docs/adr/0003-lizenz-agpl.md). Kartendaten © OpenStreetMap-Mitwirkende (ODbL).
