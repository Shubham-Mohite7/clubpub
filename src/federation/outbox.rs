//! Outbox and collections of a club.
//!
//! Spec: §5.2 URL scheme

use crate::error::{Error, Result};
use crate::federation::FedData;
use axum::extract::Path;
use axum::response::Response;

/// `GET /v/{slug}/outbox` – outbox as `OrderedCollection`, paged
/// (`OrderedCollectionPage`) [Spec 5.1].
///
/// Spec: §5.2 URL scheme
pub async fn outbox(Path(_slug): Path<String>, _data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 Outbox"))
}

/// `GET /v/{slug}/followers` – only `totalItems`, no list (privacy)
/// [Spec 5.3 permits omitting the items].
///
/// Spec: §5.2 URL scheme
pub async fn followers(Path(_slug): Path<String>, _data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 Followers"))
}

/// `GET /v/{slug}/following` – only `totalItems` (clubs follow nobody).
///
/// Spec: §5.2 URL scheme
pub async fn following(Path(_slug): Path<String>, _data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 Following"))
}
