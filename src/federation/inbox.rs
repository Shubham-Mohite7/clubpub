//! Inboxen: Vereins-Inbox, Shared Inbox und Relay-Inbox.
//!
//! Ablauf laut Spec §5.5 („Eingang immer“): HTTP-Signatur prüfen
//! (draft-cavage, rsa-sha256) [Konv], keyId-Besitzer = `actor` der Activity,
//! `Digest` prüfen [Konv], `Date` im engen Zeitfenster, Domain-Blockliste,
//! Duplikate über `id` verwerfen, dann `202 Accepted` und asynchron
//! verarbeiten ([`crate::federation::activities::handle_inbound`]).
//! Fehlende oder falsche Signatur → `401` (AK-09).
//!
//! Spec: §5.2 URL-Schema, §5.5 Eingehende Activities

use crate::error::{Error, Result};
use crate::federation::FedData;
use axum::body::Bytes;
use axum::extract::Path;
use axum::http::HeaderMap;
use axum::response::Response;

/// `POST /v/{slug}/inbox` – Inbox eines Vereins [Spec 5.2].
///
/// Spec: §5.2 URL-Schema, §5.5 Eingehende Activities
pub async fn actor_inbox(
    Path(_slug): Path<String>,
    _data: FedData,
    _headers: HeaderMap,
    _body: Bytes,
) -> Result<Response> {
    Err(Error::NotImplemented("§5.5 Inbox"))
}

/// `POST /inbox` – Shared Inbox [Spec 7.1.3].
///
/// Spec: §5.2 URL-Schema, §5.5 Eingehende Activities
pub async fn shared_inbox(_data: FedData, _headers: HeaderMap, _body: Bytes) -> Result<Response> {
    Err(Error::NotImplemented("§5.5 Shared Inbox"))
}

/// `POST /relay/inbox` – Inbox des Relay-Actors [Konv: Mobilizon].
///
/// Spec: §5.2 URL-Schema, §5.5 Follow an Relay
pub async fn relay_inbox(_data: FedData, _headers: HeaderMap, _body: Bytes) -> Result<Response> {
    Err(Error::NotImplemented("§5.5 Relay-Inbox"))
}
