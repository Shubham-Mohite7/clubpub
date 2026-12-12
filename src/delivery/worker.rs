//! Hintergrund-Worker der Zustell-Queue.
//!
//! Spec: §5.6 Zustellung, ADR 0004

use crate::error::Result;
use crate::federation::FedData;
use crate::state::AppState;
use activitypub_federation::config::FederationConfig;
use std::time::Duration;

/// Abstand zwischen zwei Durchläufen.
pub const POLL_INTERVAL: Duration = Duration::from_secs(5);

/// Läuft endlos und verarbeitet fällige Jobs.
///
/// Spec: §5.6 Zustellung
pub async fn run(federation: FederationConfig<AppState>) {
    let mut interval = tokio::time::interval(POLL_INTERVAL);
    loop {
        interval.tick().await;
        let data = federation.to_request_data();
        match process_due_jobs(&data).await {
            Ok(0) => {}
            Ok(sent) => tracing::debug!(sent, "Zustellungen verarbeitet"),
            Err(err) => tracing::warn!(%err, "Zustell-Durchlauf fehlgeschlagen"),
        }
    }
}

/// Verarbeitet alle fälligen Jobs (`status = 'pending'`,
/// `next_attempt_at <= jetzt`): signieren, senden (Timeout 10 s), bei Erfolg
/// `done`, bei Fehler `attempts + 1` und exponentieller Backoff; nach etwa
/// 3 Tagen `failed`. Liefert die Zahl der bearbeiteten Jobs.
///
/// **Stand: Stub** – verarbeitet noch nichts und liefert immer 0.
///
/// Spec: §5.6 Zustellung (AK-02, AK-06)
pub async fn process_due_jobs(_data: &FedData) -> Result<usize> {
    Ok(0)
}
