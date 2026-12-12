//! ClubPub – ActivityPub-Plattform für Vereine.
//!
//! Jeder Verein ist ein `Group`-Actor mit eigener Inbox und Outbox. Die
//! einzige Quelle der Wahrheit für das Verhalten ist `docs/spec.md`; Verweise
//! wie „Spec: §5.5“ beziehen sich darauf.
//!
//! Kennzeichnung im Code: **[Spec]** = W3C ActivityPub/AS2,
//! **[Konv]** = Mastodon- oder Mobilizon-Konvention (Spec §0.1, ADR 0007).

pub mod config;
pub mod db;
pub mod delivery;
pub mod error;
pub mod federation;
pub mod state;
pub mod web;

use activitypub_federation::config::FederationConfig;
use axum::Router;

pub use config::Config;
pub use error::{Error, Result};
pub use state::AppState;

/// Eine fertig verdrahtete Anwendung: Router plus Föderationskonfiguration.
pub struct App {
    /// HTTP-Router inklusive `FederationMiddleware`.
    pub router: Router,
    /// Föderationskonfiguration (Domain, HTTP-Client, Signaturen).
    pub federation: FederationConfig<AppState>,
}

/// Baut die Anwendung: Datenbank öffnen, Migrationen ausführen,
/// Föderation konfigurieren, Router erzeugen.
///
/// Spec: §5.7 Betrieb
pub async fn build(config: Config) -> anyhow::Result<App> {
    let pool = db::connect(&config.database_path()).await?;
    db::migrate(&pool).await?;
    let state = AppState::new(config, pool);
    let federation = federation::config(state).await?;
    let router = web::routes::router(federation.clone());
    Ok(App { router, federation })
}
