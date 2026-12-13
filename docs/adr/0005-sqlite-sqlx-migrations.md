# 0005 – SQLite with sqlx and embedded migrations

- Status: Accepted
- Date: 2026-12-12
- Spec: §2.2, §5.3, §5.7

## Context

A single file as database simplifies operations and backup (§5.7). The spec
names sqlx with compile-time checked queries.

## Decision

- sqlx 0.9 with SQLite (bundled libsqlite3, no system library required).
- Connection with `journal_mode=WAL`, `foreign_keys=ON`, `busy_timeout`.
- Migrations live in `migrations/`, are embedded into the binary via
  `sqlx::migrate!()` and run at startup.
- The first migration contains `instance`, `actor`, `event`, `follower`,
  `delivery_job` (§5.3, column "Migration 1"). Further tables come with the
  respective feature.
- `follower.remote_actor_id` stores the URI without a foreign key: the
  `remote_actor` cache can be purged independently.
- For `query!` macros, `cargo sqlx prepare` will be used later and `.sqlx/`
  committed, so CI builds without a database (`SQLX_OFFLINE=true`).

## Consequences

- Postgres (Phase 3) requires its own migrations; SQL therefore stays as
  portable as possible (no SQLite-specific types except `INTEGER PRIMARY KEY`).
- Timestamps as RFC 3339 text in UTC.
