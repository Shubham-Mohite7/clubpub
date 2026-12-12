# 0003 – Lizenz AGPL-3.0 und Verträglichkeit der Abhängigkeiten

- Status: Angenommen
- Datum: 2026-12-12
- Spec: §2.2 („Lizenz der Bibliothek vor dem Start prüfen“)

## Kontext

ClubPub soll unter der AGPL-3.0 stehen: Wer die Software als Dienst betreibt und
verändert, muss den Quelltext seinen Nutzern anbieten. Zu prüfen war, ob
`activitypub_federation` und die übrigen Abhängigkeiten dazu passen.

## Prüfung (Stand Cargo.lock vom 2026-12-12)

| Crate | Lizenz | Bewertung |
|---|---|---|
| `activitypub_federation` 0.6.6 | AGPL-3.0 | Gleiche Lizenz – passt. Sie erzwingt umgekehrt, dass ClubPub AGPL-kompatibel lizenziert sein muss. |
| `http-signature-normalization` 0.7.1, `http-signature-normalization-reqwest` 0.12.0 | AGPL-3.0 | Gleiche Lizenz – passt. |
| `activitystreams-kinds` 0.3.0 | GPL-3.0 | GPLv3 §13 erlaubt ausdrücklich die Kombination mit AGPLv3-Werken – passt. |
| `webpki-roots` | CDLA-Permissive-2.0 | Permissive Datenlizenz – passt. |
| übrige (axum, tokio, sqlx, askama, serde, …) | MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0, Unlicense | Permissiv – passt. |

Keine Abhängigkeit steht unter einer mit der AGPL unverträglichen Lizenz.

## Entscheidung

- ClubPub steht unter **AGPL-3.0-only** (`license = "AGPL-3.0-only"` in
  `Cargo.toml`, Volltext in `LICENSE`). Das entspricht dem SPDX-Bezeichner, den
  `activitypub_federation` verwendet („AGPL-3.0“ = „AGPL-3.0-only“).
- Die von MapLibre GL JS (BSD-3-Clause) und pmtiles.js (BSD-3-Clause)
  ausgelieferten Dateien behalten ihre Lizenzhinweise in `static/vendor/`.
- Kartendaten (OpenStreetMap, ODbL) erfordern eine Namensnennung in der Karte.

## Konsequenzen

- Jede Instanz muss den Quelltext (inkl. eigener Änderungen) anbieten; die
  Weboberfläche verlinkt deshalb im Footer auf das Repository.
- Neue Abhängigkeiten werden bei der Aufnahme auf Lizenz geprüft. Ein
  automatischer Check (z. B. `cargo deny`) ist als Aufgabe in `docs/tasks.md` erfasst.
- Ob „-or-later“ gewünscht ist, kann später entschieden werden (nur mit Zustimmung
  aller Beitragenden).
