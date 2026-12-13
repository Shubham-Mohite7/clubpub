//! Persistent delivery queue in SQLite (table `delivery_job`).
//!
//! Replaces the in-memory queue of `activitypub_federation`, so nothing is
//! lost on restart. Each job is sent via `SendActivityTask` (signature per
//! draft-cavage [Conv]).
//!
//! Spec: §2.2 (delivery), §5.6 Delivery, ADR 0004

pub mod worker;

use crate::db::models::Actor;
use crate::error::{Error, Result};
use crate::federation::FedData;
use url::Url;

/// Creates delivery jobs for an activity: one job per target server, bundled
/// via `sharedInbox`, otherwise the individual inbox.
///
/// Spec: §5.6 Delivery
pub async fn enqueue(
    _actor: &Actor,
    _activity: &serde_json::Value,
    _inboxes: Vec<Url>,
    _data: &FedData,
) -> Result<()> {
    Err(Error::NotImplemented("§5.6 Delivery: enqueue"))
}
