# 0006 – Eingebettete statische Dateien, Kachel-Datei extern

- Status: Angenommen
- Datum: 2026-12-12
- Spec: §2.2, §5.2, §5.7

## Kontext

Die Spec verlangt eine Binary mit eingebetteten Templates und statischen Dateien,
keine externen Skripte (§5.7) und eine selbst gehostete PMTiles-Datei fürs
Saarland. Eine solche Datei ist mehrere hundert MB groß und wird unabhängig von
der Software aktualisiert.

## Entscheidung

- Templates: askama, zur Kompilierzeit in die Binary übersetzt.
- `static/` wird per `rust-embed` eingebettet und unter `/static/…` ausgeliefert.
  Darin liegen eigenes CSS/JS sowie unter `static/vendor/` MapLibre GL JS und
  pmtiles.js in festen Versionen. Sie werden mit `scripts/fetch-vendor.sh`
  aus der npm-Registry geholt und eingecheckt, nicht per CDN geladen.
- Die Kachel-Datei liegt als `saarland.pmtiles` im `data_dir`, wird nicht
  eingebettet und unter `/tiles/saarland.pmtiles` mit HTTP-Range-Unterstützung
  (`tower-http::services::ServeFile`) ausgeliefert. Im Repository liegt nur ein
  Platzhalter mit Anleitung zur Erzeugung (z. B. `pmtiles extract` aus einem
  Protomaps-Build mit Saarland-Bounding-Box).

## Konsequenzen

- Die Binary bleibt klein; Kartenupdates brauchen kein Release.
- Backup umfasst SQLite-Datei und Kachel-Datei (§5.7).
- Ohne Kachel-Datei zeigt die Karte nur einen leeren Hintergrund; Liste und
  Feeds funktionieren weiter.
