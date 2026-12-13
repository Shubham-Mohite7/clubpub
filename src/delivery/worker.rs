//! Background worker of the delivery queue.
//!
//! Spec: §5.6 Delivery, ADR 0004

use crate::error::Result;
use crate::federation::FedData;
use crate::state::AppState;
use activitypub_federation::config::FederationConfig;
use std::time::Duration;

/// Interval between two runs.
pub const POLL_INTERVAL: Duration = Duration::from_secs(5);

/// Runs forever and processes due jobs.
///
/// Spec: §5.6 Delivery
pub async fn run(federation: FederationConfig<AppState>) {
    let mut interval = tokio::time::interval(POLL_INTERVAL);
    loop {
        interval.tick().await;
        let data = federation.to_request_data();
        match process_due_jobs(&data).await {
            Ok(0) => {}
            Ok(sent) => tracing::debug!(sent, "deliveries processed"),
            Err(err) => tracing::warn!(%err, "delivery run failed"),
        }
    }
}

/// Processes all due jobs (`status = 'pending'`, `next_attempt_at <= now`):
/// sign, send (timeout 10 s), mark `done` on success; on failure
/// `attempts + 1` with exponential backoff; `failed` after roughly 3 days.
/// Returns the number of processed jobs.
///
/// **Status: stub** – processes nothing yet and always returns 0.
///
/// Spec: §5.6 Delivery (AC-02, AC-06)
pub async fn process_due_jobs(_data: &FedData) -> Result<usize> {
    Ok(0)
}
