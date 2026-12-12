//! Outbox und Collections eines Vereins.
//!
//! Spec: §5.2 URL-Schema

use crate::error::{Error, Result};
use crate::federation::FedData;
use axum::extract::Path;
use axum::response::Response;

/// `GET /v/{slug}/outbox` – Outbox als `OrderedCollection`, seitenweise
/// (`OrderedCollectionPage`) [Spec 5.1].
///
/// Spec: §5.2 URL-Schema
pub async fn outbox(Path(_slug): Path<String>, _data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 Outbox"))
}

/// `GET /v/{slug}/followers` – nur `totalItems`, keine Liste (Datenschutz)
/// [Spec 5.3 erlaubt das Weglassen der Elemente].
///
/// Spec: §5.2 URL-Schema
pub async fn followers(Path(_slug): Path<String>, _data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 Followers"))
}

/// `GET /v/{slug}/following` – nur `totalItems` (Vereine folgen niemandem).
///
/// Spec: §5.2 URL-Schema
pub async fn following(Path(_slug): Path<String>, _data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 Following"))
}
