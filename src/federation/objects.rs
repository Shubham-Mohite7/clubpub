//! Ausgehende Objekte: `Event` (FEP-8a8e plus Mobilizon-Felder), `Note`, `Place`.
//!
//! Eingehende Objekte werden tolerant geparst: `#[serde(default)]`, unbekannte
//! Felder werden ignoriert (Spec §2.2).
//!
//! Spec: §5.4 Ausgehende Objekte

use activitypub_federation::kinds::object::{EventType, NoteType, PlaceType};
use axum::extract::Path;
use axum::response::Response;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::{Error, Result};
use crate::federation::FedData;

/// Ort als AS2 `Place` [Spec], mit optionaler `PostalAddress` (schema.org,
/// Mobilizon) [Konv].
///
/// Spec: §5.4 (Verein: `location`; Termin: `location` mit `address`)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    #[serde(rename = "type")]
    pub kind: PlaceType,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<PostalAddress>,
}

/// Postanschrift nach schema.org `PostalAddress` [Konv: Mobilizon].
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
    pub address_country: Option<String>,
}

fn postal_address_type() -> String {
    "PostalAddress".to_owned()
}

/// Termin als AS2 `Event` nach FEP-8a8e mit Mobilizon-Feldern.
///
/// Im MVP gilt `joinMode: external` mit `externalParticipationUrl` auf die
/// eigene Terminseite; keine Zusagen per Föderation (Spec §4, §0.3 Q-01).
/// Keine Anhänge vom Typ `Image`.
///
/// Spec: §5.4 Ausgehende Objekte – Termin
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    #[serde(rename = "type")]
    pub kind: EventType,
    pub id: Url,
    pub attributed_to: Url,
    pub name: String,
    /// HTML; enthält Datum und Ort zusätzlich im Text, weil Mastodon nur Titel
    /// und Link zeigt (Spec §5.4, AK-02).
    pub content: String,
    pub start_time: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_time: Option<String>,
    /// IANA-Zeitzone, z. B. `Europe/Berlin` [Konv: Mobilizon].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Place>,
    /// `external` im MVP [Konv: Mobilizon].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join_mode: Option<String>,
    /// Link auf die eigene Terminseite [Konv: Mobilizon].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_participation_url: Option<Url>,
    pub to: Vec<Url>,
    pub cc: Vec<Url>,
    pub published: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
}

/// Mitteilung als AS2 `Note` [Spec].
///
/// Spec: §4 F-03 Mitteilungen, §5.3 `note`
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

/// `GET /e/{uuid}` – Termin als HTML oder AS2-JSON.
///
/// Spec: §5.2 URL-Schema, §5.4 Termin
pub async fn event(Path(_uuid): Path<String>, _data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /e/{uuid}"))
}

/// `GET /n/{uuid}` – Mitteilung als HTML oder AS2-JSON.
///
/// Spec: §5.2 URL-Schema
pub async fn note(Path(_uuid): Path<String>, _data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /n/{uuid}"))
}
