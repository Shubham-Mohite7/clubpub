# 0004 – Own delivery queue in SQLite

- Status: Accepted
- Date: 2026-12-12
- Spec: §2.2, §3, §5.6

## Context

`activitypub_federation` ships a delivery queue with retries, but keeps jobs
only in memory. After a restart or crash, deliveries would be lost. The spec
requires backoff over roughly three days (§5.6) – which does not survive a
restart in memory.

## Decision

- Table `delivery_job` (§5.3): one row per target inbox and activity, with the
  signing actor (`actor_id`), `payload` (finished JSON), `attempts`,
  `next_attempt_at`, `status`, `last_error`.
- A background worker (`delivery::worker`) fetches due jobs, signs and sends
  them. The library is used only as a signing and sending tool:
  `SendActivityTask::prepare(...)` for exactly one inbox, then `sign_and_send`.
  For this, the stored activity is deserialized into a wrapper type that
  implements `ActivityHandler` only for `id()` and `actor()`.
- The library's own queue (`queue_activity`) is not used.
- Exponential backoff, timeout 10 s, give up after roughly 3 days (§5.6); the
  exact steps are defined in the spec when implemented.

## Consequences

- Deliveries survive restarts; backups contain open jobs.
- Write load on SQLite grows with the number of target servers, but stays small
  according to §3.
- If `SendActivityTask::prepare` turns out unsuitable, the signature is created
  directly via the library's signing functions; this only changes
  `delivery::worker`.
