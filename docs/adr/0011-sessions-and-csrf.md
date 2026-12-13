# 0011 – Sessions and CSRF protection

- Status: Accepted
- Date: 2026-12-13
- Spec: §5.3, §5.10.2, §5.11.2, AC-21, AC-22; Q-09

## Context

The backend is headless (ADR 0009); club accounts and admins log in through
JSON endpoints and the UI is served from the same origin by the reverse proxy
(§5.7.4). We need a login mechanism that can be revoked, survives restarts,
and needs little machinery. The user base is small (clubs), so one database
lookup per authenticated request is cheap.

## Decision

- **Server-side sessions** in the table `session` (§5.3). The cookie carries a
  random 256-bit value; only its SHA-256 is stored, so a leaked database or
  backup does not yield usable sessions.
- Cookie `__Host-session` with `HttpOnly; Secure; SameSite=Lax; Path=/`
  (§5.11.2, AC-21). The `__Host-` prefix forces `Secure`, `Path=/` and no
  `Domain`, so sibling subdomains cannot set or overwrite it.
- Idle and absolute timeouts as in §5.11.2; a new session on login; password
  change or reset revokes all other sessions of the account.
- **CSRF** (§5.10.2, AC-22): every non-GET request needs
  `Content-Type: application/json` and an `Origin` equal to `[web] base_url`
  (or `Sec-Fetch-Site: same-origin`), otherwise `403 csrf_failed`. The API
  sends no CORS headers, so a cross-site page cannot send JSON with
  credentials without a preflight that is never granted. `SameSite=Lax`
  is a second layer, not the only one.
- Session-dependent responses carry `Cache-Control: no-store`.
- The session layer is implemented in the backend on top of the `session`
  table (a small extractor and middleware); no session crate.

## Consequences

- Immediate revocation (logout, password change, suspension) by deleting rows.
- One indexed lookup per authenticated request; expired rows are purged
  (`session(expires_at)` index).
- **UIs must be same-origin.** A UI on another origin cannot log in until
  Phase 2 (bearer tokens plus CORS, Q-09); that will be a new ADR.
- No CSRF token handling in the UI; the UI only has to send JSON via
  `fetch` with the cookie.
- Non-browser clients can set `Origin` freely; this is acceptable because
  CSRF is a browser-only attack and such clients hold their own credentials.

## Alternatives considered

- **Signed stateless cookies or JWT:** no lookup, but no revocation without
  adding a deny-list, which is a session table by another name.
- **Synchronizer (double-submit) CSRF token:** works, but adds UI plumbing and
  state; JSON-only plus `Origin` is simpler for a same-origin API and follows
  the OWASP guidance on custom content types and Fetch metadata.
- **`tower-sessions` crate:** convenient, but its sqlx store crates may lag the
  sqlx version pinned by ADR 0005, and the cookie name, hashing of the token
  and revocation by account would need customising anyway. Our own table
  keeps ADR 0005 (one sqlx, embedded migrations) consistent.
- **Bearer tokens:** needed for third-party UIs on other origins; deferred to
  Phase 2 (Q-09).
