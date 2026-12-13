# 0017 – Region- and language-neutral core

- Status: Accepted
- Date: 2026-12-13
- Spec: §5.14, §5.4.3, §5.7.2, §5.9, §5.11.1, §5.11.7, §5.13

## Context

ClubPub started as a project for the clubs (*Vereine*) of the Saarland,
Germany. Revisions 1–3 of the spec and the first slices of code therefore
built German into the core: German date lines (`Sa, 12.06.2027, 14:00 Uhr`),
status prefixes and category labels, German feed routes (`/karte.geojson`,
`/termine.ics`), German web paths as defaults, `Europe/Berlin`, the Saarland
bounding box and postal codes (`66xxx`), German legal forms (`e.V.`), German
mail texts and German law (Impressum, TDDDG) as requirements.

The project is meant to be shared publicly and reused by clubs elsewhere. A
club in Lyon or Leeds should not have to patch the code.

## Decision

- The core contains **no hard-coded region, country, language, time zone or
  law**. Everything that differs per instance comes from configuration
  (`[instance]`, `[web]`, `[legal]`) or from **locale modules**.
- **Locales** (`en`, `de` to start) are compiled into the binary and selected
  by `[instance] language` (default `en`). They hold every server-generated
  text: date/place lines, status prefixes, category labels, RSS title dates,
  mails and the default self-declaration. They format dates themselves, so
  output does not depend on the host's system locale.
- **Neutral defaults:** language `en`, timezone `UTC`, no region, country,
  bounding box or postal-code rule, English `[web]` paths.
- **English routes** for feeds: `/map.geojson`, `/events.ics`, `/events.rss`.
- **Legal form** is `registered`/`unregistered`; registration number and
  registry are free text.
- **Legal texts** (terms of use, self-declaration) are operator files; the
  spec describes Germany as an example jurisdiction (§5.13.1).
- The **Saarland pilot and the demo** keep German texts and the Saarland region
  purely through configuration.

## Consequences

- Revision-4 work in the code: a locale module and its use in dates, feeds and
  objects; new configuration keys; route renames; a migration for
  `legal_form` values; neutral `config.example.toml`; the demo configuration
  sets the Saarland values explicitly.
- Routes change before the first release, so no compatibility aliases are
  kept.
- Adding a language is a self-contained contribution: one locale module plus
  tests.
- Some formatting differs subtly between languages (e.g. 24-hour clock in both
  `en` and `de` for now); a richer formatter can come later without changing
  the configuration.
