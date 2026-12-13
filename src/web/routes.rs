//! Router: all endpoints from spec §5.2.
//!
//! Spec: §5.2 URL scheme

use crate::error::{Error, Result};
use crate::federation::{self, FedData};
use crate::state::AppState;
use crate::web::{assets, templates};
use activitypub_federation::config::{FederationConfig, FederationMiddleware};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use tower_http::trace::TraceLayer;

/// Builds the router with all routes from spec §5.2.
///
/// Spec: §5.2 URL scheme
pub fn router(federation: FederationConfig<AppState>) -> Router {
    Router::new()
        // Operations
        .route("/healthz", get(healthz))
        // [Conv] discovery
        .route(
            "/.well-known/webfinger",
            get(federation::webfinger::webfinger),
        )
        .route(
            "/.well-known/nodeinfo",
            get(federation::nodeinfo::well_known),
        )
        .route("/nodeinfo/2.1", get(federation::nodeinfo::nodeinfo))
        // [Spec] actors, inbox, outbox, collections
        .route("/v/:slug", get(federation::actors::club))
        .route("/v/:slug/inbox", post(federation::inbox::actor_inbox))
        .route("/v/:slug/outbox", get(federation::outbox::outbox))
        .route("/v/:slug/followers", get(federation::outbox::followers))
        .route("/v/:slug/following", get(federation::outbox::following))
        .route("/inbox", post(federation::inbox::shared_inbox))
        // [Conv] relay for Mobilizon
        .route("/relay", get(federation::actors::relay))
        .route("/relay/inbox", post(federation::inbox::relay_inbox))
        // Objects
        .route("/e/:uuid", get(federation::objects::event))
        .route("/n/:uuid", get(federation::objects::note))
        // Feeds and map
        .route("/termine.ics", get(events_ical))
        .route("/karte.geojson", get(map_geojson))
        // Web interface
        .route("/", get(index))
        .route("/static/*path", get(assets::static_file))
        .route("/tiles/saarland.pmtiles", get(assets::tiles))
        .layer(FederationMiddleware::new(federation))
        .layer(TraceLayer::new_for_http())
}

/// `GET /healthz` – `200 ok` if the database responds.
///
/// Spec: §5.2 URL scheme (`/healthz`)
pub async fn healthz(data: FedData) -> Result<&'static str> {
    crate::db::ping(&data.db).await?;
    Ok("ok")
}

/// `GET /` – home page with map and list.
///
/// Spec: §4 F-04, §5.2 URL scheme
pub async fn index(data: FedData) -> Response {
    templates::render(&templates::IndexTemplate {
        domain: &data.config.domain,
    })
}

/// `GET /karte.geojson` – active clubs and upcoming events as a GeoJSON
/// `FeatureCollection`, filterable by category and date.
///
/// Spec: §5.2 URL scheme, §4 F-04 (AC-07)
pub async fn map_geojson(_data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /karte.geojson"))
}

/// `GET /termine.ics` – global iCal feed (RFC 5545).
///
/// Spec: §5.2 URL scheme, §4 F-05 (AC-08)
pub async fn events_ical(_data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /termine.ics"))
}

/// `GET /v/{slug}.ics` – iCal feed of a club (RFC 5545).
/// Called from [`federation::actors::club`].
///
/// Spec: §5.2 URL scheme, §4 F-05 (AC-08)
pub async fn club_ical(_slug: &str, _data: &FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /v/{slug}.ics"))
}

/// `GET /v/{slug}.rss` – RSS feed of a club.
/// Called from [`federation::actors::club`].
///
/// Spec: §5.2 URL scheme, §4 F-05
pub async fn club_rss(_slug: &str, _data: &FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /v/{slug}.rss"))
}
