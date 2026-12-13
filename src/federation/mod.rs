//! Federation: actors, objects, activities, inbox/outbox, WebFinger, NodeInfo.
//!
//! Built on `activitypub_federation` 0.6 (ADR 0002). The library's own
//! in-memory queue is not used; outgoing activities go through
//! [`crate::delivery`] (ADR 0004).
//!
//! Spec: §5.2 URL scheme, §5.4 Outgoing objects, §5.5 Incoming activities

pub mod activities;
pub mod actors;
pub mod inbox;
pub mod nodeinfo;
pub mod objects;
pub mod outbox;
pub mod webfinger;

use crate::error::{Error, Result};
use crate::state::AppState;
use activitypub_federation::config::{Data, FederationConfig};
use axum::http::{header, HeaderValue};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// Request data of the federation library with our application state.
pub type FedData = Data<AppState>;

/// AS2 media type for outgoing objects [Spec 3.2].
pub const ACTIVITY_JSON: &str = "application/activity+json";

/// Serializes `value` as JSON with an explicit `Content-Type`, e.g.
/// `application/activity+json` [Spec 3.2] or `application/jrd+json` [Conv].
///
/// Spec: §5.2 content negotiation
pub fn json_response<T: Serialize>(value: &T, content_type: &'static str) -> Result<Response> {
    let body = serde_json::to_string(value).map_err(|err| Error::Internal(err.into()))?;
    let mut response = body.into_response();
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    Ok(response)
}

/// Creates the federation configuration for the instance.
///
/// Spec: §2.2 Rust stack, §5.7 Operations (`domain`, `debug`)
pub async fn config(state: AppState) -> anyhow::Result<FederationConfig<AppState>> {
    let domain = state.config.domain.clone();
    let debug = state.config.debug;
    let config = FederationConfig::builder()
        .domain(domain)
        .app_data(state)
        .debug(debug)
        .build()
        .await?;
    Ok(config)
}
