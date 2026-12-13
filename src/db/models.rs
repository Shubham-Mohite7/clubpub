//! Row types of the tables from the first migration.
//!
//! Spec: §5.3 Data model

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Instance metadata (exactly one row).
///
/// Spec: §5.3 `instance`
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Instance {
    pub id: i64,
    pub domain: String,
    pub name: String,
    pub description: String,
    pub default_timezone: String,
    pub created_at: String,
}

/// Local actor: club (`group`) or relay (`relay`).
///
/// Spec: §5.3 `actor` (revision 2), §5.4 Outgoing objects
#[derive(Debug, Clone, FromRow)]
pub struct Actor {
    pub id: i64,
    pub kind: String,
    pub slug: String,
    pub ap_id: String,
    pub name: String,
    pub summary: String,
    pub category: Option<String>,
    pub legal_form: Option<String>,
    pub register_nr: Option<String>,
    pub register_court: Option<String>,
    pub website: Option<String>,
    pub street: Option<String>,
    pub postal_code: Option<String>,
    pub locality: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub osm_ref: Option<String>,
    pub status: String,
    pub status_reason: Option<String>,
    pub approved_at: Option<String>,
    pub discoverable: bool,
    /// NULL after the deletion has been delivered (§5.3).
    pub private_key_pem: Option<String>,
    pub public_key_pem: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Event.
///
/// Spec: §5.3 `event`, §5.4 Event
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

/// Follower of a local actor.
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

/// Job in the persistent delivery queue.
///
/// Spec: §5.3 `delivery_job`, §5.6 Delivery, ADR 0004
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
