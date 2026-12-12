# 0005 – SQLite mit sqlx und eingebetteten Migrationen

- Status: Angenommen
- Datum: 2026-12-12
- Spec: §2.2, §5.3, §5.7

## Kontext

Eine Datei als Datenbank vereinfacht Betrieb und Backup (§5.7). Die Spec nennt
sqlx mit zur Kompilierzeit geprüften Abfragen.

## Entscheidung

- sqlx 0.9 mit SQLite (gebündelte libsqlite3, keine Systembibliothek nötig).
- Verbindung mit `journal_mode=WAL`, `foreign_keys=ON`, `busy_timeout`.
- Migrationen liegen in `migrations/` und werden per `sqlx::migrate!()` in die
  Binary eingebettet und beim Start ausgeführt.
- Die erste Migration enthält `instance`, `actor`, `event`, `follower`,
  `delivery_job` (§5.3, Spalte „Migration 1“). Weitere Tabellen kommen mit dem
  jeweiligen Feature.
- `follower.remote_actor_id` speichert die URI ohne Fremdschlüssel: Der Cache
  `remote_actor` kann unabhängig geleert werden.
- Für `query!`-Makros wird später `cargo sqlx prepare` genutzt und `.sqlx/`
  eingecheckt, damit CI ohne Datenbank baut (`SQLX_OFFLINE=true`).

## Konsequenzen

- Postgres (Phase 3) erfordert eigene Migrationen; SQL bleibt deshalb möglichst
  portabel (keine SQLite-spezifischen Typen außer `INTEGER PRIMARY KEY`).
- Zeitstempel als RFC-3339-Text in UTC.
