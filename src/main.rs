//! Einstiegspunkt der ClubPub-Binary.
//!
//! Aufruf: `clubpub [pfad/zur/config.toml]` (Standard: `config.toml`).
//! Spec: §5.7 Betrieb

use anyhow::Context;
use clubpub::{delivery, Config};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "config.toml".to_owned());
    let config = Config::load(&path).with_context(|| format!("Konfiguration {path}"))?;
    let listen = config.listen;

    let app = clubpub::build(config).await?;

    // Spec: §5.6 Zustellung – eigene, persistente Queue (ADR 0004).
    let worker = tokio::spawn(delivery::worker::run(app.federation.clone()));

    let listener = tokio::net::TcpListener::bind(listen)
        .await
        .with_context(|| format!("Bind auf {listen}"))?;
    tracing::info!(%listen, "ClubPub gestartet");
    axum::serve(listener, app.router)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    worker.abort();
    Ok(())
}

async fn shutdown_signal() {
    if let Err(err) = tokio::signal::ctrl_c().await {
        tracing::error!(%err, "Signal-Handler konnte nicht installiert werden");
    }
    tracing::info!("Fahre herunter");
}
