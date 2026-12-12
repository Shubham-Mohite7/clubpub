# CLAUDE.md – Arbeitsregeln für ClubPub

## Grundregel: erst Spec, dann Test, dann Code

1. **Spec:** `docs/spec.md` ist die einzige Quelle der Wahrheit. Jede Änderung am
   Verhalten beginnt dort. Weicht etwas von der Spec ab oder ist etwas unklar:
   zuerst die Spec ändern (und im Änderungsprotokoll §0.2 eintragen) oder
   nachfragen – **bevor** Code geschrieben wird.
2. **Test:** Für jedes Akzeptanzkriterium (§5.8, AK-xx) existiert ein Test in
   `tests/acceptance.rs`, dessen Name das Kriterium trägt. Noch nicht gebaute
   Features sind mit `#[ignore = "..."]` markiert. Wird ein Feature gebaut, wird
   zuerst der Test aktiviert bzw. geschärft, dann der Code geschrieben.
3. **Code:** Jede öffentliche Funktion, die Spec-Verhalten umsetzt, verweist im
   Doc-Kommentar auf ihren Abschnitt, z. B. `/// Spec: §5.5 Eingehende Activities`.

## Weitere Regeln

- Architekturentscheidungen kommen als ADR nach `docs/adr/` (fortlaufend nummeriert).
- Aufgaben stehen in `docs/tasks.md`, jede mit Verweis auf ihren Spec-Abschnitt.
- Protokollverhalten kennzeichnen: `[Spec]` = W3C ActivityPub/AS2,
  `[Konv]` = Mastodon-/Mobilizon-Konvention (z. B. HTTP Signatures, WebFinger, NodeInfo).
- Vor jedem Commit: `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`.
- Kleine, thematisch abgeschlossene Commits.
