# 0013 – Per-host delivery health

- Status: Accepted
- Date: 2026-12-13
- Spec: §0.3 (Q-03), §5.3 (`host_health`), §5.5 (recovery by inbound request), §5.6
- Relates to: 0004

## Context

ADR 0004 gives every delivery job its own retry schedule: ten attempts over
about 70 hours (§5.6). That is correct for a single flaky delivery, but it
treats each job in isolation. If a remote server is down for days, every
activity for every follower on that host burns all ten attempts, the worker
spends its per-host concurrency (2) on requests that cannot succeed, and the
SQLite write load grows with the number of waiting jobs.

Two existing implementations solve this at host level:

- Mastodon's `DeliveryFailureTracker` records one failure per day per host; after
  7 distinct failure days the host becomes an `UnavailableDomain` and gets no
  deliveries until it shows signs of life (a successful delivery or inbound
  request).
- Lemmy runs one worker per instance and persists a `fail_count` per instance;
  the wait between attempts grows with it, and a success resets it.

Q-03 in the spec asked whether ClubPub should defer such servers.

## Decision

Keep the per-job schedule of ADR 0004 and add a host-level state in the table
`host_health` (§5.3), as specified in §5.6:

- A host failure is a `5xx`, timeout, DNS, TLS or connect error. Permanent `4xx`
  results do not count against the host.
- **Degraded** after 5 consecutive host failures across all jobs. Pending jobs
  for the host wait; one probe job is sent per `next_probe_at` (1 h, 6 h, then
  daily). Waiting jobs keep their attempt count, so a short outage does not
  exhaust them.
- **Unavailable** after 7 days without success: no new jobs for the host
  (§5.6 Recipients), one probe per day, old jobs become `failed` after 3 days.
- **Recovery** on any successful delivery or any validly signed inbound request
  from the host (§5.5); waiting jobs become due, spread over 10 minutes.
- The admin sees the state in `GET /api/v1/admin/hosts` (§5.10).

The 7-day threshold and the recovery rule follow Mastodon; the consecutive
failure counter and probing follow Lemmy. Failures are counted consecutively
(not per day) because ClubPub's volume is low and a day-based counter would
need many days of data to trigger.

## Consequences

- A dead host costs a handful of probe requests instead of ten attempts per job.
- Jobs for a degraded host can wait longer than the 70 hours of the schedule,
  because waiting does not consume attempts; the 3-day rule for unavailable
  hosts bounds this.
- One more table to write on every delivery result; updates must be cheap and
  must not hold a transaction across the HTTP request.
- Inbound signed requests become a second input to the delivery logic (§5.5
  calls into `host_health`).
- The thresholds are constants in the spec; making them configurable is not
  needed for the MVP.
