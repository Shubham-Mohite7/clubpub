//! NodeInfo 2.1 [Conv] – software information for other servers.
//!
//! Spec: §5.2 URL scheme

use crate::error::{Error, Result};
use crate::federation::FedData;
use axum::response::Response;

/// `GET /.well-known/nodeinfo` – link to the NodeInfo 2.1 document [Conv].
///
/// Spec: §5.2 URL scheme
pub async fn well_known(_data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 NodeInfo"))
}

/// `GET /nodeinfo/2.1` – NodeInfo document (software `clubpub`, protocol
/// `activitypub`, user counts) [Conv].
///
/// Spec: §5.2 URL scheme
pub async fn nodeinfo(_data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 NodeInfo 2.1"))
}
