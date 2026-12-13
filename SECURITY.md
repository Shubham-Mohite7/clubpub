# Security policy

ClubPub talks to arbitrary servers on the internet, verifies signatures and
fetches remote documents, so security reports are very welcome.

## Supported versions

ClubPub has not had a release yet. Security fixes go to the `main` branch.
Once releases exist, the latest release will be supported.

## Reporting a vulnerability

**Please do not open a public issue.** Report privately through GitHub:
**Security → Report a vulnerability** on this repository
([direct link](https://github.com/viberfasend/clubpub/security/advisories/new)).

Please include what you found, how to reproduce it, and the impact you expect.
You will get an acknowledgement within a week. Once a fix is available, the
advisory is published with credit to you, unless you prefer otherwise.

## Especially interesting areas

- HTTP Signature verification of incoming activities (spec §5.5.4)
- SSRF protection for remote fetches and deliveries (spec §5.12)
- HTML sanitising of incoming and outgoing content (spec §5.11.4)
- Sessions, CSRF protection and passwords (spec §5.10.2, §5.11.2)
- Handling of private keys and backups (spec §5.7.5)
