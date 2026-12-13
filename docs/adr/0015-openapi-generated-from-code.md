# 0015 – OpenAPI document generated from code with utoipa

- Status: Accepted
- Date: 2026-12-13
- Spec: §2.2, §5.8 (AC-17), §5.10.1
- Relates to: 0002, 0003, 0009

## Context

ADR 0009 makes the JSON API under `/api/v1` the contract between the backend
and any web UI. Third-party UI authors need an exact machine-readable
description. The spec requires an OpenAPI 3.1 document generated from the code,
served at `/api/v1/openapi.json`, and AC-17 requires that it lists exactly the
implemented routes (§5.10.1, §5.8).

The stack is axum 0.7 (`Cargo.toml`: `axum = "0.7.9"`; ADR 0002), and the
licence is AGPL-3.0 (ADR 0003).

## Decision

Use `utoipa` 5.x with `utoipa-axum` 0.1.x:

```toml
utoipa = "5"          # OpenAPI 3.1 by default; MIT OR Apache-2.0
utoipa-axum = "0.1"   # 0.1.3 (0.1.4 is yanked); requires axum 0.7, utoipa 5
```

- Request and response types derive `ToSchema`; handlers carry
  `#[utoipa::path]`; routes are registered with `utoipa_axum::routes!` through
  `OpenApiRouter`, so a route and its documentation cannot be added separately.
- The finished `OpenApi` value is served as JSON at `/api/v1/openapi.json`.
- AC-17 stays as an independent test: it compares the document's paths and
  methods with the router and validates the document against the OpenAPI 3.1
  schema.

Research (2026-12-13, crates.io and docs.rs):

- `utoipa` 6.0.0 (2026-09-22) is current, `utoipa-axum` 0.3.0 requires
  `axum` 0.8. `utoipa-axum` 0.2.0 already requires axum 0.8; 0.1.3 requires
  axum 0.7 and utoipa 5.
- Both crates are MIT OR Apache-2.0, compatible with AGPL-3.0.
- Move to utoipa 6 and utoipa-axum 0.3 together with the axum 0.8 upgrade.

## Alternatives considered

- **Hand-written YAML:** drifts from the code; AC-17 would only detect it late.
- **`aide`:** also generates from code, but with a smaller ecosystem and
  schemas via `schemars`; no advantage that outweighs utoipa's wide use.
- **Code generation from a YAML spec (spec first):** removes drift in the
  other direction, but generated server stubs fit axum and the typed domain
  code poorly and add a build step.

## Consequences

- One more set of derives and attributes on every API type and handler.
- Documentation and implementation live in the same file; review catches drift.
- The pinned crates stay on axum 0.7 until a deliberate upgrade; `cargo deny`
  or the licence review of ADR 0003 must be repeated for the new crates.
- Schema details (e.g. JSON Merge Patch `null` versus absent, §5.10.1) may need
  manual schema attributes; AC-17 does not check them.
