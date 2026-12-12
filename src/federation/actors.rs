//! Lokale Actors: Verein als `Group` und Relay-Actor.
//!
//! Spec: §5.2 URL-Schema, §5.4 Ausgehende Objekte

use crate::error::{Error, Result};
use crate::federation::FedData;
use activitypub_federation::kinds::actor::{ApplicationType, GroupType};
use activitypub_federation::protocol::public_key::PublicKey;
use axum::extract::Path;
use axum::response::Response;
use serde::{Deserialize, Serialize};
use url::Url;

/// AS2-Darstellung eines Vereins als `Group` [Spec].
///
/// Felder nach dem Beispiel in Spec §5.4. `publicKey` ist für HTTP Signatures
/// nötig [Konv].
///
/// Spec: §5.4 Ausgehende Objekte – Verein
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    #[serde(rename = "type")]
    pub kind: GroupType,
    pub id: Url,
    pub preferred_username: String,
    pub name: String,
    #[serde(default)]
    pub summary: Option<String>,
    pub inbox: Url,
    pub outbox: Url,
    pub followers: Url,
    pub endpoints: Endpoints,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::federation::objects::Place>,
    pub public_key: PublicKey,
}

/// `endpoints` eines Actors [Spec 4.1].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Endpoints {
    /// Shared Inbox [Spec 7.1.3].
    pub shared_inbox: Url,
}

/// AS2-Darstellung des Relay-Actors für Mobilizon-Instanzen [Konv].
///
/// Spec: §5.2 (`/relay`), §5.5 Follow an Relay
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Relay {
    #[serde(rename = "type")]
    pub kind: ApplicationType,
    pub id: Url,
    pub preferred_username: String,
    pub inbox: Url,
    pub outbox: Url,
    pub followers: Url,
    pub endpoints: Endpoints,
    pub public_key: PublicKey,
}

/// `GET /v/{slug}` – Verein als HTML oder AS2-JSON per Content Negotiation.
/// Leitet `GET /v/{slug}.ics` und `GET /v/{slug}.rss` an die Feeds weiter,
/// weil axum 0.7 keine Segment-Suffixe im Routenmuster kennt.
///
/// Spec: §5.2 URL-Schema, §5.4 Ausgehende Objekte – Verein
pub async fn verein(Path(slug): Path<String>, data: FedData) -> Result<Response> {
    if let Some(slug) = slug.strip_suffix(".ics") {
        return crate::web::routes::verein_ical(slug, &data).await;
    }
    if let Some(slug) = slug.strip_suffix(".rss") {
        return crate::web::routes::verein_rss(slug, &data).await;
    }
    Err(Error::NotImplemented("§5.2 GET /v/{slug}"))
}

/// `GET /relay` – Relay-Actor als AS2-JSON [Konv].
///
/// Spec: §5.2 URL-Schema, §5.5 Follow an Relay
pub async fn relay(_data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /relay"))
}
