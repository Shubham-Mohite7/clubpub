//! RSS feeds (RSS 2.0), serialized by hand (ADR 0016).
//!
//! Spec: §5.9.5

use crate::error::{Error, Result};
use crate::federation::FedData;
use axum::http::{HeaderMap, Uri};
use axum::response::Response;

/// `GET /termine.rss` – global RSS feed.
///
/// Spec: §5.9.5, §5.2
pub async fn events_rss(_headers: HeaderMap, _uri: Uri, _data: &FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.9.5 GET /termine.rss"))
}

/// `GET /v/{slug}.rss` – RSS feed of a club.
///
/// Spec: §5.9.5, §5.2
pub async fn club_rss(
    _slug: &str,
    _headers: HeaderMap,
    _uri: Uri,
    _data: &FedData,
) -> Result<Response> {
    Err(Error::NotImplemented("§5.9.5 GET /v/{slug}.rss"))
}
