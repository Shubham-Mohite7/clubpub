# 0002 – Rust, axum 0.7 und activitypub_federation 0.6

- Status: Angenommen
- Datum: 2026-12-12
- Spec: §1, §2

## Kontext

Die Spec (§2.1) begründet die Wahl von Rust und `activitypub_federation` (Lemmy).
Die Bibliothek liegt stabil als 0.6.6 vor; 0.7 ist nur als Beta veröffentlicht.
Version 0.6.6 hängt von **axum 0.7** ab (Middleware `FederationMiddleware`,
Extraktor `ActivityData`). Aktuell ist axum 0.8.

## Entscheidung

- Rust Edition 2021, axum **0.7.x**, `activitypub_federation` **0.6.x** mit
  Feature `axum` (ohne actix-web).
- askama für serverseitige Templates; askama ≥ 0.13 hat keine axum-Integration
  mehr, Templates werden zu `String` gerendert und als `Html` ausgeliefert.
- `tokio` als Laufzeit, `tracing` für Logs.
- Die Anwendung ist eine Bibliothek (`src/lib.rs`) plus dünnes `src/main.rs`,
  damit Integrationstests den Router direkt ansprechen können.

## Konsequenzen

- Kein Wechsel auf axum 0.8, solange keine stabile `activitypub_federation`-Version
  dies unterstützt. Ein Upgrade betrifft dann vor allem `web::routes` und
  `federation::inbox`.
- `reqwest` in der Bibliothek nutzt rustls (ring); keine OpenSSL-Abhängigkeit,
  was die statische musl-Binary erleichtert.
