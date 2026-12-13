//! Entry point of the ClubPub binary.
//!
//! Usage: `clubpub [path/to/config.toml]` (default: `config.toml`).
//! Spec: §5.7 Operations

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
    let config = Config::load(&path).with_context(|| format!("configuration {path}"))?;
    let listen = config.listen;

    let app = clubpub::build(config).await?;

    // Spec: §5.12 – best-effort warning when the clock is not
    // NTP-synchronised (signatures are checked against a ±1 h window).
    clubpub::clock::warn_if_unsynchronized().await;

    // Spec: §5.5.4 step 8 (inbound queue, ADR 0010) and §5.6 Delivery –
    // own, persistent queues (ADR 0004).
    let inbox_worker = tokio::spawn(clubpub::federation::activities::run(app.federation.clone()));
    let delivery_worker = tokio::spawn(delivery::worker::run(app.federation.clone()));

    let listener = tokio::net::TcpListener::bind(listen)
        .await
        .with_context(|| format!("bind to {listen}"))?;
    tracing::info!(%listen, "ClubPub started");
    // §5.12: ConnectInfo gives the handlers the peer address for the rate
    // limits (X-Forwarded-For is honoured only from trusted proxies).
    axum::serve(
        listener,
        app.router
            .into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    inbox_worker.abort();
    delivery_worker.abort();
    Ok(())
}

async fn shutdown_signal() {
    if let Err(err) = tokio::signal::ctrl_c().await {
        tracing::error!(%err, "failed to install signal handler");
    }
    tracing::info!("shutting down");
}
