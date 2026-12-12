# 0001 – Spec-getriebene Entwicklung

- Status: Angenommen
- Datum: 2026-12-12
- Spec: alle Abschnitte

## Kontext

ClubPub muss mit fremder Software (Mastodon, Mobilizon) zusammenarbeiten. Fehler
im Protokollverhalten sind schwer zu finden und betreffen andere Server. Das
Verhalten soll deshalb an einer Stelle festgelegt und überprüfbar sein.

## Entscheidung

- `docs/spec.md` ist die einzige Quelle der Wahrheit. Abschnitte sind nummeriert
  (`§5.5`), Akzeptanzkriterien tragen IDs (`AK-01` …).
- Reihenfolge immer: **erst Spec, dann Test, dann Code** (siehe `CLAUDE.md`).
- Jedes Akzeptanzkriterium hat einen Test in `tests/acceptance.rs`, benannt nach
  der ID und dem Kriterium. Noch nicht gebaute Features sind `#[ignore]`.
- Code, der Spec-Verhalten umsetzt, verweist per Doc-Kommentar auf den Abschnitt
  (`/// Spec: §5.5 Eingehende Activities`).
- Aufgaben in `docs/tasks.md`, jede mit Spec-Verweis.

## Konsequenzen

- Abweichungen werden sichtbar: Wer Code ändert, ohne dass die Spec passt, muss
  zuerst die Spec ändern und im Änderungsprotokoll (§0.2) begründen.
- `cargo test -- --ignored` zeigt jederzeit, welche Akzeptanzkriterien noch offen sind.
- Das Claude-Docs-Dokument, aus dem die Spec stammt, wird nicht mehr gepflegt.
