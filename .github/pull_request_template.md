## What and why

<!-- What does this change do, and which spec section (§x.y) or task does it implement? -->

## Checklist

- [ ] Behaviour changes are in `docs/spec.md` first, with a change-log row (§0.2)
- [ ] Tests added or enabled (acceptance criteria in `tests/acceptance.rs`)
- [ ] Public functions cite their spec section (`/// Spec: §x.y`)
- [ ] `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test` pass
- [ ] New dependencies have an AGPL-compatible licence (`cargo deny check`)
- [ ] `CHANGELOG.md` updated if users or operators notice the change
