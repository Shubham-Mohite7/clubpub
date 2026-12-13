# Tile file (placeholder)

The map file `saarland.pmtiles` is **not** embedded and not committed
(spec §2.2, ADR 0006). It belongs in the data directory (`data_dir` in
`config.toml`) and is served under `/tiles/saarland.pmtiles` with HTTP range
support.

## Producing it

Cut an extract from a Protomaps basemap build with the
[`pmtiles` CLI](https://github.com/protomaps/go-pmtiles) (Saarland bounding box):

```bash
pmtiles extract https://build.protomaps.com/<DATE>.pmtiles data/saarland.pmtiles --bbox=6.35,49.1,7.41,49.64 --maxzoom=15
```

Replace `<DATE>` with a current build (see maps.protomaps.com/builds).
Map data: © OpenStreetMap contributors, ODbL.
