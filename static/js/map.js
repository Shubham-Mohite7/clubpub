// ClubPub – map with MapLibre GL JS and a self-hosted PMTiles file.
// Spec: §2.2 Map, §4 F-04, ADR 0006. No external resources (spec §5.7):
// no fonts/glyphs, hence no labels for now. UI text is German (ADR 0008).
(function () {
  "use strict";

  // Saarland, roughly
  var BOUNDS = [[6.35, 49.1], [7.41, 49.64]];

  function init() {
    var el = document.getElementById("map");
    if (!el) return;
    if (typeof maplibregl === "undefined" || typeof pmtiles === "undefined") {
      el.textContent = "Karte nicht verfügbar: MapLibre-Dateien fehlen (scripts/fetch-vendor.sh).";
      return;
    }

    var protocol = new pmtiles.Protocol();
    maplibregl.addProtocol("pmtiles", protocol.tile);

    var tilesUrl = "pmtiles://" + location.origin + el.dataset.tiles;

    // Minimal style for a Protomaps basemap schema (layers: earth, water,
    // landuse, roads, boundaries).
    var style = {
      version: 8,
      sources: {
        base: { type: "vector", url: tilesUrl, attribution: "© OpenStreetMap" }
      },
      layers: [
        { id: "background", type: "background", paint: { "background-color": "#f2efe9" } },
        { id: "earth", type: "fill", source: "base", "source-layer": "earth", paint: { "fill-color": "#f2efe9" } },
        { id: "landuse", type: "fill", source: "base", "source-layer": "landuse", paint: { "fill-color": "#dfe8d4", "fill-opacity": 0.6 } },
        { id: "water", type: "fill", source: "base", "source-layer": "water", paint: { "fill-color": "#a9cbe8" } },
        { id: "roads", type: "line", source: "base", "source-layer": "roads", paint: { "line-color": "#ffffff", "line-width": 1 } },
        { id: "boundaries", type: "line", source: "base", "source-layer": "boundaries", paint: { "line-color": "#9a8fa8", "line-dasharray": [2, 2] } }
      ]
    };

    var map = new maplibregl.Map({ container: el, style: style, bounds: BOUNDS });
    map.addControl(new maplibregl.NavigationControl(), "top-right");

    // Clubs and events from /karte.geojson (spec §5.2, AC-07).
    map.on("load", function () {
      fetch(el.dataset.geojson, { headers: { Accept: "application/geo+json" } })
        .then(function (res) { return res.ok ? res.json() : null; })
        .then(function (data) {
          if (!data) return;
          map.addSource("vereine", { type: "geojson", data: data });
          map.addLayer({
            id: "vereine",
            type: "circle",
            source: "vereine",
            paint: { "circle-radius": 6, "circle-color": "#005ea8", "circle-stroke-color": "#fff", "circle-stroke-width": 2 }
          });
        })
        .catch(function () { /* map stays without points */ });
    });
  }

  document.addEventListener("DOMContentLoaded", init);
})();
