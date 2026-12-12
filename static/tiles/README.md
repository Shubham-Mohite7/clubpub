# Kachel-Datei (Platzhalter)

Die Kartendatei `saarland.pmtiles` wird **nicht** eingebettet und nicht
eingecheckt (Spec §2.2, ADR 0006). Sie gehört ins Datenverzeichnis
(`data_dir` in `config.toml`) und wird unter `/tiles/saarland.pmtiles` mit
HTTP-Range-Unterstützung ausgeliefert.

## Erzeugen

Mit dem [`pmtiles`-CLI](https://github.com/protomaps/go-pmtiles) einen Ausschnitt
aus einem Protomaps-Basemap-Build schneiden (Bounding Box Saarland):

```bash
pmtiles extract https://build.protomaps.com/<DATUM>.pmtiles data/saarland.pmtiles --bbox=6.35,49.1,7.41,49.64 --maxzoom=15
```

`<DATUM>` durch einen aktuellen Build ersetzen (siehe maps.protomaps.com/builds).
Kartendaten: © OpenStreetMap-Mitwirkende, ODbL.
