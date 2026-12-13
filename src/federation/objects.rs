//! Outgoing objects: `Event` (FEP-8a8e plus Mobilizon fields), `Note`, `Place`.
//!
//! Incoming objects are parsed leniently: `#[serde(default)]`, unknown fields
//! are ignored (spec §2.2).
//!
//! Spec: §5.4 Outgoing objects

use activitypub_federation::kinds::object::{EventType, NoteType, PlaceType};
use axum::extract::Path;
use axum::response::Response;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::{Error, Result};
use crate::federation::FedData;

/// Location as AS2 `Place` [Spec], with optional `PostalAddress` (schema.org,
/// Mobilizon) [Conv].
///
/// Spec: §5.4 (club: `location`; event: `location` with `address`)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    #[serde(rename = "type")]
    pub kind: PlaceType,
    /// Omitted when empty (e.g. a club with coordinates only, §5.4.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<PostalAddress>,
}

/// Postal address per schema.org `PostalAddress` [Conv: Mobilizon]. Empty
/// fields are omitted; `addressRegion`/`addressCountry` come from
/// `[instance] region`/`country` (§5.4.1, §5.4.3).
///
/// Spec: §5.4.1 `location.address`, §5.4.3 Event `location.address`
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostalAddress {
    #[serde(rename = "type", default = "postal_address_type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street_address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address_locality: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address_region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address_country: Option<String>,
}

fn postal_address_type() -> String {
    "PostalAddress".to_owned()
}

/// Event as AS2 `Event` per FEP-8a8e with Mobilizon fields.
///
/// In the MVP, `joinMode: external` applies with `externalParticipationUrl`
/// pointing to the own event page; no RSVPs via federation (spec §4, §0.3
/// Q-01). No attachments of type `Image`.
///
/// Spec: §5.4 Outgoing objects – event
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    #[serde(rename = "type")]
    pub kind: EventType,
    pub id: Url,
    pub attributed_to: Url,
    pub name: String,
    /// HTML; also contains date and place in the text, because Mastodon shows
    /// only title and link (spec §5.4, AC-02).
    pub content: String,
    pub start_time: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// IANA time zone, e.g. `Europe/Berlin` [Conv: Mobilizon].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Place>,
    /// `external` in the MVP [Conv: Mobilizon].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join_mode: Option<String>,
    /// Link to the own event page [Conv: Mobilizon].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_participation_url: Option<Url>,
    pub to: Vec<Url>,
    pub cc: Vec<Url>,
    pub published: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
}

/// Announcement as AS2 `Note` [Spec].
///
/// Spec: §4 F-03 Announcements, §5.3 `note`
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    #[serde(rename = "type")]
    pub kind: NoteType,
    pub id: Url,
    pub attributed_to: Url,
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_reply_to: Option<Url>,
    pub to: Vec<Url>,
    pub cc: Vec<Url>,
    pub published: String,
}

/// `GET /e/{uuid}` – event as HTML or AS2 JSON.
///
/// Spec: §5.2 URL scheme, §5.4 Event
pub async fn event(Path(_uuid): Path<String>, _data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /e/{uuid}"))
}

/// `GET /n/{uuid}` – announcement as HTML or AS2 JSON.
///
/// Spec: §5.2 URL scheme
pub async fn note(Path(_uuid): Path<String>, _data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /n/{uuid}"))
}
