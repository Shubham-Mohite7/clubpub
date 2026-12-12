#!/usr/bin/env bash
# Holt MapLibre GL JS und pmtiles.js in festen Versionen aus der npm-Registry
# nach static/vendor/ (Spec §2.2, §5.7: keine externen Skripte; ADR 0006).
# Prüft die sha512-Integrität aus den Registry-Metadaten.
set -euo pipefail

MAPLIBRE_VERSION="5.24.1"
PMTILES_VERSION="4.5.0"

root="$(cd "$(dirname "$0")/.." && pwd)"
dest="$root/static/vendor"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

fetch() {
  local name="$1" version="$2"
  local meta tarball integrity
  meta="$(curl -fsS "https://registry.npmjs.org/$name/$version")"
  tarball="$(printf '%s' "$meta" | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["dist"]["tarball"])')"
  integrity="$(printf '%s' "$meta" | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["dist"]["integrity"])')"
  curl -fsS "$tarball" -o "$work/$name.tgz"
  actual="sha512-$(openssl dgst -sha512 -binary "$work/$name.tgz" | base64 -w0)"
  if [ "$actual" != "$integrity" ]; then
    echo "Integritätsprüfung fehlgeschlagen für $name@$version" >&2
    exit 1
  fi
  mkdir -p "$work/$name"
  tar -xzf "$work/$name.tgz" -C "$work/$name"
}

fetch maplibre-gl "$MAPLIBRE_VERSION"
fetch pmtiles "$PMTILES_VERSION"

mkdir -p "$dest"
cp "$work/maplibre-gl/package/dist/maplibre-gl.js" "$dest/maplibre-gl.js"
cp "$work/maplibre-gl/package/dist/maplibre-gl.css" "$dest/maplibre-gl.css"
cp "$work/maplibre-gl/package/LICENSE.txt" "$dest/LICENSE-maplibre-gl.txt"
cp "$work/pmtiles/package/dist/pmtiles.js" "$dest/pmtiles.js"
# Das npm-Paket von pmtiles enthält keine LICENSE-Datei.
cat > "$dest/LICENSE-pmtiles.txt" <<NOTE
pmtiles $PMTILES_VERSION (npm) – BSD-3-Clause
Copyright (c) Protomaps LLC
Volltext: https://github.com/protomaps/PMTiles/blob/main/LICENSE
NOTE

echo "maplibre-gl $MAPLIBRE_VERSION und pmtiles $PMTILES_VERSION nach $dest kopiert."
