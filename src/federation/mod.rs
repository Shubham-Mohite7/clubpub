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

use crate::state::AppState;
use activitypub_federation::config::{Data, FederationConfig};

/// Request data of the federation library with our application state.
pub type FedData = Data<AppState>;

/// AS2 media type for outgoing objects [Spec 3.2].
pub const ACTIVITY_JSON: &str = "application/activity+json";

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
