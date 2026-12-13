#!/usr/bin/env bash
# Fetches MapLibre GL JS and pmtiles.js at pinned versions from the npm registry
# into static/vendor/ (spec §2.2, §5.7: no external scripts; ADR 0006).
# Verifies the sha512 integrity from the registry metadata.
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
    echo "Integrity check failed for $name@$version" >&2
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
# The pmtiles npm package ships no LICENSE file.
cat > "$dest/LICENSE-pmtiles.txt" <<NOTE
pmtiles $PMTILES_VERSION (npm) – BSD-3-Clause
Copyright (c) Protomaps LLC
Full text: https://github.com/protomaps/PMTiles/blob/main/LICENSE
NOTE

echo "Copied maplibre-gl $MAPLIBRE_VERSION and pmtiles $PMTILES_VERSION to $dest."
