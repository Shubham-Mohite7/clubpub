//! Router: alle Endpunkte aus Spec §5.2.
//!
//! Spec: §5.2 URL-Schema

use crate::error::{Error, Result};
use crate::federation::{self, FedData};
use crate::state::AppState;
use crate::web::{assets, templates};
use activitypub_federation::config::{FederationConfig, FederationMiddleware};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use tower_http::trace::TraceLayer;

/// Baut den Router mit allen Routen aus Spec §5.2.
///
/// Spec: §5.2 URL-Schema
pub fn router(federation: FederationConfig<AppState>) -> Router {
    Router::new()
        // Betrieb
        .route("/healthz", get(healthz))
        // [Konv] Auffindbarkeit
        .route(
            "/.well-known/webfinger",
            get(federation::webfinger::webfinger),
        )
        .route(
            "/.well-known/nodeinfo",
            get(federation::nodeinfo::well_known),
        )
        .route("/nodeinfo/2.1", get(federation::nodeinfo::nodeinfo))
        // [Spec] Actors, Inbox, Outbox, Collections
        .route("/v/:slug", get(federation::actors::verein))
        .route("/v/:slug/inbox", post(federation::inbox::actor_inbox))
        .route("/v/:slug/outbox", get(federation::outbox::outbox))
        .route("/v/:slug/followers", get(federation::outbox::followers))
        .route("/v/:slug/following", get(federation::outbox::following))
        .route("/inbox", post(federation::inbox::shared_inbox))
        // [Konv] Relay für Mobilizon
        .route("/relay", get(federation::actors::relay))
        .route("/relay/inbox", post(federation::inbox::relay_inbox))
        // Objekte
        .route("/e/:uuid", get(federation::objects::event))
        .route("/n/:uuid", get(federation::objects::note))
        // Feeds und Karte
        .route("/termine.ics", get(termine_ical))
        .route("/karte.geojson", get(karte_geojson))
        // Weboberfläche
        .route("/", get(index))
        .route("/static/*path", get(assets::static_file))
        .route("/tiles/saarland.pmtiles", get(assets::tiles))
        .layer(FederationMiddleware::new(federation))
        .layer(TraceLayer::new_for_http())
}

/// `GET /healthz` – `200 ok`, wenn die Datenbank antwortet.
///
/// Spec: §5.2 URL-Schema (`/healthz`)
pub async fn healthz(data: FedData) -> Result<&'static str> {
    crate::db::ping(&data.db).await?;
    Ok("ok")
}

/// `GET /` – Startseite mit Karte und Liste.
///
/// Spec: §4 F-04, §5.2 URL-Schema
pub async fn index(data: FedData) -> Response {
    templates::render(&templates::IndexTemplate {
        domain: &data.config.domain,
    })
}

/// `GET /karte.geojson` – aktive Vereine und kommende Termine als GeoJSON
/// `FeatureCollection`, filterbar nach Kategorie und Datum.
///
/// Spec: §5.2 URL-Schema, §4 F-04 (AK-07)
pub async fn karte_geojson(_data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /karte.geojson"))
}

/// `GET /termine.ics` – globaler iCal-Feed (RFC 5545).
///
/// Spec: §5.2 URL-Schema, §4 F-05 (AK-08)
pub async fn termine_ical(_data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /termine.ics"))
}

/// `GET /v/{slug}.ics` – iCal-Feed eines Vereins (RFC 5545).
/// Aufgerufen aus [`federation::actors::verein`].
///
/// Spec: §5.2 URL-Schema, §4 F-05 (AK-08)
pub async fn verein_ical(_slug: &str, _data: &FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /v/{slug}.ics"))
}

/// `GET /v/{slug}.rss` – RSS-Feed eines Vereins.
/// Aufgerufen aus [`federation::actors::verein`].
///
/// Spec: §5.2 URL-Schema, §4 F-05
pub async fn verein_rss(_slug: &str, _data: &FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /v/{slug}.rss"))
}
