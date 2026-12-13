# Contributing to ClubPub

Thanks for your interest! ClubPub is at an early stage, so feedback on the
[specification](docs/spec.md) is as valuable as code.

## Ways to help

- **Try the [demo](demo/)** and tell us what is unclear.
- **Interoperability reports:** if you run Mastodon, Mobilizon or another
  Fediverse server and can test against a ClubPub instance, use the
  *Interoperability report* issue template.
- **Spec review:** open an issue that names the section (e.g. `§5.4.3`).
- **Code:** pick an open item from [`docs/tasks.md`](docs/tasks.md) – please
  comment on an issue first so work is not duplicated.
- **Clubs in the Saarland** interested in the pilot: open an issue or get in
  touch with the maintainers.

## The workflow: spec → test → code

1. **Spec.** [`docs/spec.md`](docs/spec.md) is the single source of truth. A
   change in behaviour starts there, with a row in the change log (§0.2). If
   something is unclear, ask in an issue before writing code.
2. **Test.** Every acceptance criterion (§5.8, `AC-xx`) has a test in
   [`tests/acceptance.rs`](tests/acceptance.rs) whose name carries the
   criterion. Features not yet built are `#[ignore]`d. Enable or sharpen the
   test first, then write the code.
3. **Code.** Public functions that implement spec behaviour cite their
   section in the doc comment, e.g. `/// Spec: §5.5 Incoming activities`.
   Protocol behaviour is marked `[Spec]` (W3C) or `[Conv]` (Mastodon or
   Mobilizon convention).

Architecture decisions go into [`docs/adr/`](docs/adr/) as numbered ADRs.

## Before you open a pull request

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

CI runs the same checks plus a licence and advisory check
([`cargo deny`](deny.toml)). New dependencies must have a licence compatible
with AGPL-3.0 ([ADR 0003](docs/adr/0003-license-agpl.md)).

- **Language:** English for code, comments, docs and commit messages;
  user-facing text in the web interface is German
  ([ADR 0008](docs/adr/0008-english-as-repository-language.md)).
- **Commits:** small and self-contained, [Conventional
  Commits](https://www.conventionalcommits.org/) style (`feat:`, `fix:`,
  `docs:`, `test:`, `build:`).
- **No unwrap/expect** outside tests; errors go through `src/error.rs`.

## AI-assisted development

Much of this code is written with AI coding assistants, guided by the spec and
reviewed by a human. [`CLAUDE.md`](CLAUDE.md) holds the working rules given to
them; they apply to human contributors just the same. Contributions made with
AI tools are welcome under the same rules: you are responsible for what you
submit, and it must pass review, tests and the licence check.

## Licence

By contributing you agree that your contributions are licensed under the
[AGPL-3.0-only](LICENSE) licence of the project.
