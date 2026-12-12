//! Föderation: Actors, Objekte, Activities, Inbox/Outbox, WebFinger, NodeInfo.
//!
//! Basis ist `activitypub_federation` 0.6 (ADR 0002). Die bibliothekseigene
//! In-Memory-Queue wird nicht genutzt; ausgehende Activities laufen über
//! [`crate::delivery`] (ADR 0004).
//!
//! Spec: §5.2 URL-Schema, §5.4 Ausgehende Objekte, §5.5 Eingehende Activities

pub mod activities;
pub mod actors;
pub mod inbox;
pub mod nodeinfo;
pub mod objects;
pub mod outbox;
pub mod webfinger;

use crate::state::AppState;
use activitypub_federation::config::{Data, FederationConfig};

/// Request-Daten der Föderationsbibliothek mit unserem Anwendungszustand.
pub type FedData = Data<AppState>;

/// AS2-Medientyp für ausgehende Objekte [Spec 3.2].
pub const ACTIVITY_JSON: &str = "application/activity+json";

/// Erzeugt die Föderationskonfiguration für die Instanz.
///
/// Spec: §2.2 Rust-Stack, §5.7 Betrieb (`domain`, `debug`)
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
