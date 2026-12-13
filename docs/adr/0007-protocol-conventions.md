# 0007 – Marking W3C spec vs. Fediverse conventions

- Status: Accepted
- Date: 2026-12-12
- Spec: §0.1, §5.2, §5.5, §5.6

## Context

ActivityPub (W3C Recommendation, 2018) defines objects, activities,
inbox/outbox and their semantics, but leaves server-to-server authentication
(Appendix B.1) and actor discovery open. Mastodon established conventions for
these, without which federation is impossible.

## Decision

ClubPub adheres strictly to the W3C specification where it defines something,
and explicitly marks everything else – in the spec and in doc comments:

| Mechanism | Source | Marker |
|---|---|---|
| Actor object, inbox, outbox, followers, sharedInbox, content negotiation | W3C ActivityPub §3–§7 | [Spec] |
| Follow/Accept/Undo, Create/Update/Delete, Like/Announce, Flag | W3C ActivityPub §7, AS2 Vocabulary | [Spec] |
| HTTP Signatures (draft-cavage-http-signatures-12, rsa-sha256), `Digest` header | Mastodon | [Conv] |
| WebFinger (RFC 7033) with `acct:` URIs | Mastodon (the RFC is an IETF standard, its use in the Fediverse is convention) | [Conv] |
| NodeInfo 2.1 | Fediverse convention | [Conv] |
| Relay actor, `joinMode`, `externalParticipationUrl` | Mobilizon | [Conv] |
| Event representation | FEP-8a8e | [Conv] (FEP) |

## Consequences

- Code modules for conventions (`federation::webfinger`, `federation::nodeinfo`)
  carry `[Conv]` in their module doc comment.
- RFC 9421 signatures (Phase 3) can be added later without touching the
  [Spec] parts.
