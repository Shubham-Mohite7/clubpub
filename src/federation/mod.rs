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
pub mod local_actor;
pub mod nodeinfo;
pub mod objects;
pub mod outbox;
pub mod relay;
pub mod remote_actor;
pub mod signatures;
pub mod verifier;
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

/// Creates the federation configuration for the instance: domain, debug
/// flag, `http_signature_compat` (signs `(request-target) content-type date
/// digest host` without `(created)` – required for Mastodon) [Conv], the
/// relay actor as `signed_fetch_actor` (secure-mode fetches [Spec 7.7]),
/// and the [`verifier::ClubUrlVerifier`] for the domain blocklist (§5.12).
///
/// Spec: §2.2 Rust stack, §5.5.4 (library coverage table), §5.7 Operations,
/// §5.12 (SSRF)
pub async fn config(state: AppState) -> anyhow::Result<FederationConfig<AppState>> {
    let domain = state.config.domain.clone();
    let debug = state.config.debug;
    let db = state.db.clone();
    let relay = crate::db::actors::find_actor_by_slug(&db, "relay")
        .await?
        .ok_or_else(|| anyhow::anyhow!("relay actor missing (ensure_relay must run first)"))?;
    let relay = local_actor::LocalActor::new(relay)?;
    let verifier = verifier::ClubUrlVerifier::new(db, debug);
    let config = FederationConfig::builder()
        .domain(domain)
        .app_data(state)
        .debug(debug)
        // §5.5.4 coverage table: draft-10 style signatures without
        // `(created)`/`(expires)`, required for Mastodon compatibility [Conv].
        .http_signature_compat(true)
        .url_verifier(Box::new(verifier))
        // Signed fetches (secure mode) are signed with the relay actor [Spec].
        .signed_fetch_actor(&relay)
        .build()
        .await?;
    Ok(config)
}
