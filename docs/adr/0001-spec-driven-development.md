# 0001 – Spec-driven development

- Status: Accepted
- Date: 2026-12-12
- Spec: all sections

## Context

ClubPub must interoperate with foreign software (Mastodon, Mobilizon). Errors in
protocol behaviour are hard to find and affect other servers. Behaviour should
therefore be defined in one place and be verifiable.

## Decision

- `docs/spec.md` is the single source of truth. Sections are numbered
  (`§5.5`), acceptance criteria carry IDs (`AC-01` …).
- Order is always: **spec first, then test, then code** (see `CLAUDE.md`).
- Every acceptance criterion has a test in `tests/acceptance.rs`, named after
  its ID and the criterion. Features not yet built are `#[ignore]`.
- Code implementing spec behaviour refers to its section in a doc comment
  (`/// Spec: §5.5 Incoming activities`).
- Tasks live in `docs/tasks.md`, each with a spec reference.

## Consequences

- Deviations become visible: whoever changes code without the spec matching
  must first change the spec and justify it in the change log (§0.2).
- `cargo test -- --ignored` shows at any time which acceptance criteria are open.
- The Claude Docs document the spec was imported from is no longer maintained.
