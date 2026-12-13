//! iCal feeds (RFC 5545), serialized by hand (ADR 0016).
//!
//! Spec: §5.9.4

use crate::error::{Error, Result};
use crate::federation::FedData;
use axum::http::{HeaderMap, Uri};
use axum::response::Response;

/// `GET /termine.ics` – global iCal feed.
///
/// Spec: §5.9.4, §5.2
pub async fn events_ical(_headers: HeaderMap, _uri: Uri, _data: &FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.9.4 GET /termine.ics"))
}

/// `GET /v/{slug}.ics` – iCal feed of a club.
///
/// Spec: §5.9.4, §5.2
pub async fn club_ical(
    _slug: &str,
    _headers: HeaderMap,
    _uri: Uri,
    _data: &FedData,
) -> Result<Response> {
    Err(Error::NotImplemented("§5.9.4 GET /v/{slug}.ics"))
}
