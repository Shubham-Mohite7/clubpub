//! NodeInfo 2.1 [Konv] – Software-Informationen für andere Server.
//!
//! Spec: §5.2 URL-Schema

use crate::error::{Error, Result};
use crate::federation::FedData;
use axum::response::Response;

/// `GET /.well-known/nodeinfo` – Verweis auf das NodeInfo-2.1-Dokument [Konv].
///
/// Spec: §5.2 URL-Schema
pub async fn well_known(_data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 NodeInfo"))
}

/// `GET /nodeinfo/2.1` – NodeInfo-Dokument (Software `clubpub`, Protokoll
/// `activitypub`, Nutzerzahlen) [Konv].
///
/// Spec: §5.2 URL-Schema
pub async fn nodeinfo(_data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 NodeInfo 2.1"))
}
