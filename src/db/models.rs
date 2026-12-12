//! Zeilentypen der Tabellen aus der ersten Migration.
//!
//! Spec: §5.3 Datenmodell

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Instanz-Metadaten (genau eine Zeile).
///
/// Spec: §5.3 `instance`
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Instance {
    pub id: i64,
    pub domain: String,
    pub name: String,
    pub description: String,
    pub created_at: String,
}

/// Lokaler Actor: Verein (`group`) oder Relay (`relay`).
///
/// Spec: §5.3 `actor`, §5.4 Ausgehende Objekte
#[derive(Debug, Clone, FromRow)]
pub struct Actor {
    pub id: i64,
    pub kind: String,
    pub slug: String,
    pub ap_id: String,
    pub name: String,
    pub summary: String,
    pub category: Option<String>,
    pub register_nr: Option<String>,
    pub website: Option<String>,
    pub street: Option<String>,
    pub postal_code: Option<String>,
    pub locality: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub osm_ref: Option<String>,
    pub status: String,
    pub private_key_pem: String,
    pub public_key_pem: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Termin.
///
/// Spec: §5.3 `event`, §5.4 Termin
#[derive(Debug, Clone, FromRow)]
pub struct Event {
    pub uuid: String,
    pub actor_id: i64,
    pub name: String,
    pub content: String,
    pub start_time: String,
    pub end_time: Option<String>,
    pub timezone: String,
    pub all_day: bool,
    pub status: String,
    pub location_name: Option<String>,
    pub street: Option<String>,
    pub postal_code: Option<String>,
    pub locality: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub published: String,
    pub updated: Option<String>,
    pub deleted: Option<String>,
}

/// Follower eines lokalen Actors.
///
/// Spec: §5.3 `follower`, §5.5 Follow
#[derive(Debug, Clone, FromRow)]
pub struct Follower {
    pub id: i64,
    pub local_actor_id: i64,
    pub remote_actor_id: String,
    pub follow_activity_id: String,
    pub created_at: String,
}

/// Auftrag in der persistenten Zustell-Queue.
///
/// Spec: §5.3 `delivery_job`, §5.6 Zustellung, ADR 0004
#[derive(Debug, Clone, FromRow)]
pub struct DeliveryJob {
    pub id: i64,
    pub actor_id: i64,
    pub inbox_url: String,
    pub payload: String,
    pub attempts: i64,
    pub next_attempt_at: String,
    pub status: String,
    pub last_error: Option<String>,
    pub created_at: String,
}
