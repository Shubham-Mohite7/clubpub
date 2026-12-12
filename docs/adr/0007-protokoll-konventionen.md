# 0007 – Kennzeichnung von W3C-Spec und Fediverse-Konventionen

- Status: Angenommen
- Datum: 2026-12-12
- Spec: §0.1, §5.2, §5.5, §5.6

## Kontext

ActivityPub (W3C Recommendation, 2018) legt Objekte, Activities, Inbox/Outbox und
deren Semantik fest, lässt aber Authentifizierung zwischen Servern
(Anhang B.1) und Actor-Auffindung offen. Mastodon hat dafür Konventionen
etabliert, ohne die keine Föderation möglich ist.

## Entscheidung

ClubPub hält sich strikt an die W3C-Spezifikation, wo sie etwas regelt, und
kennzeichnet alles andere ausdrücklich – in der Spec und in Doc-Kommentaren:

| Mechanismus | Quelle | Kennzeichnung |
|---|---|---|
| Actor-Objekt, Inbox, Outbox, Followers, sharedInbox, Content Negotiation | W3C ActivityPub §3–§7 | [Spec] |
| Follow/Accept/Undo, Create/Update/Delete, Like/Announce, Flag | W3C ActivityPub §7, AS2-Vocabulary | [Spec] |
| HTTP Signatures (draft-cavage-http-signatures-12, rsa-sha256), `Digest`-Header | Mastodon | [Konv] |
| WebFinger (RFC 7033) mit `acct:`-URIs | Mastodon (RFC selbst ist IETF-Standard, Nutzung im Fediverse Konvention) | [Konv] |
| NodeInfo 2.1 | Fediverse-Konvention | [Konv] |
| Relay-Actor, `joinMode`, `externalParticipationUrl` | Mobilizon | [Konv] |
| Event-Darstellung | FEP-8a8e | [Konv] (FEP) |

## Konsequenzen

- Code-Module für Konventionen (`federation::webfinger`, `federation::nodeinfo`)
  tragen `[Konv]` im Modul-Doc-Kommentar.
- RFC-9421-Signaturen (Phase 3) können später ergänzt werden, ohne die
  [Spec]-Teile zu berühren.
