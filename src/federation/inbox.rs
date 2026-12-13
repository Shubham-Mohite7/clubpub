//! Inboxes: club inbox, shared inbox and relay inbox.
//!
//! Flow per spec §5.5 ("always on receipt"): verify the HTTP signature
//! (draft-cavage, rsa-sha256) [Conv], keyId owner = the activity's `actor`,
//! verify `Digest` [Conv], `Date` within a narrow window, domain block list,
//! discard duplicates by `id`, then `202 Accepted` and process asynchronously
//! ([`crate::federation::activities::handle_inbound`]).
//! Missing or invalid signature → `401` (AC-09).
//!
//! Spec: §5.2 URL scheme, §5.5 Incoming activities

use crate::error::{Error, Result};
use crate::federation::FedData;
use axum::body::Bytes;
use axum::extract::Path;
use axum::http::HeaderMap;
use axum::response::Response;

/// `POST /v/{slug}/inbox` – inbox of a club [Spec 5.2].
///
/// Spec: §5.2 URL scheme, §5.5 Incoming activities
pub async fn actor_inbox(
    Path(_slug): Path<String>,
    _data: FedData,
    _headers: HeaderMap,
    _body: Bytes,
) -> Result<Response> {
    Err(Error::NotImplemented("§5.5 Inbox"))
}

/// `POST /inbox` – shared inbox [Spec 7.1.3].
///
/// Spec: §5.2 URL scheme, §5.5 Incoming activities
pub async fn shared_inbox(_data: FedData, _headers: HeaderMap, _body: Bytes) -> Result<Response> {
    Err(Error::NotImplemented("§5.5 Shared inbox"))
}

/// `POST /relay/inbox` – inbox of the relay actor [Conv: Mobilizon].
///
/// Spec: §5.2 URL scheme, §5.5 Follow to relay
pub async fn relay_inbox(_data: FedData, _headers: HeaderMap, _body: Bytes) -> Result<Response> {
    Err(Error::NotImplemented("§5.5 Relay inbox"))
}
