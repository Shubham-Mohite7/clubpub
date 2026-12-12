//! Persistente Zustell-Queue in SQLite (Tabelle `delivery_job`).
//!
//! Ersetzt die In-Memory-Queue von `activitypub_federation`, damit nach einem
//! Neustart nichts verloren geht. Versand je Job per `SendActivityTask`
//! (Signatur nach draft-cavage [Konv]).
//!
//! Spec: §2.2 (Zustellung), §5.6 Zustellung, ADR 0004

pub mod worker;

use crate::db::models::Actor;
use crate::error::{Error, Result};
use crate::federation::FedData;
use url::Url;

/// Legt Zustell-Jobs für eine Activity an: je Ziel-Server ein Job, gebündelt
/// über `sharedInbox`, sonst die einzelne Inbox.
///
/// Spec: §5.6 Zustellung
pub async fn enqueue(
    _actor: &Actor,
    _activity: &serde_json::Value,
    _inboxes: Vec<Url>,
    _data: &FedData,
) -> Result<()> {
    Err(Error::NotImplemented("§5.6 Zustellung: enqueue"))
}
