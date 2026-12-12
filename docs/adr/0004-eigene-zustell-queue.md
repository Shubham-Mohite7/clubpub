# 0004 – Eigene Zustell-Queue in SQLite

- Status: Angenommen
- Datum: 2026-12-12
- Spec: §2.2, §3, §5.6

## Kontext

`activitypub_federation` bringt eine Zustell-Queue mit Retries mit, hält die
Aufträge aber nur im Speicher. Nach einem Neustart oder Absturz gingen Zustellungen
verloren. Die Spec verlangt Backoff über etwa drei Tage (§5.6) – das übersteht
keinen Neustart im Speicher.

## Entscheidung

- Tabelle `delivery_job` (§5.3): ein Datensatz pro Ziel-Inbox und Activity, mit
  signierendem Actor (`actor_id`), `payload` (fertiges JSON), `attempts`,
  `next_attempt_at`, `status`, `last_error`.
- Ein Hintergrund-Worker (`delivery::worker`) holt fällige Jobs, signiert und
  sendet sie. Die Bibliothek wird dafür nur als Signier- und Sendewerkzeug genutzt:
  `SendActivityTask::prepare(...)` für genau eine Inbox, dann `sign_and_send`.
  Die gespeicherte Activity wird dazu in einen Wrapper-Typ deserialisiert, der
  `ActivityHandler` nur für `id()` und `actor()` implementiert.
- Die bibliothekseigene Queue (`queue_activity`) wird nicht verwendet.
- Backoff exponentiell, Timeout 10 s, Aufgeben nach etwa 3 Tagen (§5.6); die
  genauen Stufen werden mit der Umsetzung in der Spec festgelegt.

## Konsequenzen

- Zustellungen überleben Neustarts; Backups enthalten offene Jobs.
- Schreiblast auf SQLite steigt mit der Zahl der Ziel-Server, bleibt laut §3 aber klein.
- Falls `SendActivityTask::prepare` sich als ungeeignet erweist, wird die Signatur
  direkt über die Signierfunktionen der Bibliothek erzeugt; das ändert nur
  `delivery::worker`.
