# 0010 – Persistent inbound queue

- Status: Accepted
- Date: 2026-12-13
- Spec: §5.3, §5.5.4, §5.13

## Context

`activitypub_federation`'s `receive_activity` verifies the signature and then
runs `ActivityHandler::receive` inline, before the HTTP response is sent
(§5.5.4, library coverage table). If the process crashes or is restarted
after the handler has started but before it has finished – or if we answered
`202` first and processed in a spawned task – the activity is lost.
Senders (Mastodon, Mobilizon) treat `202` as delivered and do not send again.
This is the inbound counterpart of ADR 0004.

Verification must stay synchronous: an invalid signature has to be answered
with `401` (AC-09), and a key fetch that fails on the remote side with `503`
so that the sender retries (§5.5.4 steps 4–5). A `202` is only honest once the
activity is durably stored.

## Decision

- Steps 1–7 of §5.5.4 (domain block, body checks, signature, key fetch,
  duplicates) run synchronously in the request. They use the library's
  verification plus our pre-checks; the library's `receive` is not what
  performs the side effects.
- Step 8: in **one transaction** insert the id into `received_activity` and
  the verified JSON into `inbox_queue` (`status = pending`), then answer
  `202 Accepted`. The primary key of `received_activity` also settles races
  between two concurrent deliveries of the same activity.
- A background worker (like `delivery::worker`, ADR 0004) takes due rows,
  runs the activity handler, and marks the row `done`. On error it retries
  with the delivery backoff of §5.6, up to 5 attempts, then `failed` with
  `last_error`.
- `received_activity` and `inbox_queue` rows are purged after 7 days (§5.3,
  §5.13). Seven days covers the longest sender retry window we care about and
  keeps the inbound payload retention short.

## Consequences

- One extra write per received activity; negligible at the expected volume
  (§3).
- Processing is **at-least-once**: a crash between running a handler and
  marking the row `done` repeats the handler. All handlers must be idempotent
  (e.g. `Follow` upserts, `Undo` of a missing follow is a no-op, `inbox_item`
  is unique per `(activity_id, actor_id)`, so one Note can reach several
  clubs).
- Effects are delayed by the worker's polling interval; nothing in the
  protocol depends on immediate processing.
- A `failed` row is a dead letter for the admin; the sender is not informed.
- The `Date` window of one hour (step 4) is checked at receive time, not at
  processing time, so a long-queued activity is not rejected later.
- Backups contain pending activities; the 7-day purge applies to them as well.

## Alternatives considered

- **Inline processing** (library default): simplest, but loses activities on
  a crash and makes the response time depend on handler work and remote
  fetches.
- **In-memory channel** (answer `202`, process in a spawned task): fast, but
  the same loss on restart, and the sender has already stopped retrying.
- **Answer `5xx` on failure and rely on sender retries:** works only for
  failures we notice; a crash gives no response and senders' retry policies
  differ.
