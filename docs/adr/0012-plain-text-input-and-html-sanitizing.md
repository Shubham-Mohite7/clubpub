# 0012 – Plain-text input and HTML sanitizing

- Status: Accepted
- Date: 2026-12-13
- Spec: §5.3 (Text fields), §5.4, §5.5.2, §5.11.4

## Context

Clubs enter descriptions, announcements and summaries; remote servers send us
HTML in `content` and `summary`. Mastodon and Mobilizon render only a few tags
and strip the rest, so rich formatting would not arrive anyway. Any HTML we
store or serve is an XSS risk for the web UI and for other servers' clients.
Editing an event should show exactly what the club typed, not HTML converted
back to text.

## Decision

- **Text fields are stored as plain-text source** (`actor.summary`,
  `event.content`, `note.content`, §5.3). Blank line = paragraph, newline =
  `<br>`, bare `https://` URLs become links (§5.11.4).
- **HTML is generated on output**, deterministically, by the server: it
  escapes the text and builds only the whitelisted tags
  `p br a strong em ul ol li blockquote` (§5.4). The result is passed through
  the `ammonia` crate; links get `rel="nofollow noopener noreferrer"`. The
  same source always yields the same HTML, so `Update` activities do not
  change without cause.
- **Incoming remote HTML** (§5.5.2 inbox items, remote actor and object
  content) is sanitized with the same whitelist before storing; the
  sanitized value is what `inbox_item.object_json` and the API return
  (`content_html`, §5.11.4).
- The API returns both the source (for editing forms) and the generated HTML.

## Consequences

- No formatting beyond paragraphs, line breaks and links in the MVP; the
  `strong em ul ol li blockquote` tags are allowed in the whitelist for
  incoming content but the plain-text input cannot produce them yet.
- Editing returns the original text; no HTML-to-text round trip.
- One sanitizer configuration is shared by output and input, so tests can
  cover both with one set of XSS vectors.
- New dependency `ammonia` (current 4.x): licence `MIT OR Apache-2.0` on
  crates.io, compatible with AGPL-3.0 (ADR 0003); `cargo deny` must still
  confirm it with its transitive crates (html5ever and friends).
- Changing the whitelist changes generated HTML for all stored text; this is
  safe because only the source is persisted.

## Alternatives considered

- **Markdown (`pulldown-cmark`):** richer, but clubs are not Markdown users,
  the output would still need sanitizing, and Mastodon shows only a subset of
  the result.
- **Rich-text editor storing HTML:** puts sanitizing and the editor's HTML
  dialect into the data model, makes editing and diffing harder, and ties the
  backend to one UI.
