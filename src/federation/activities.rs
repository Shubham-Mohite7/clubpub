//! Activities: processing incoming and creating outgoing activities.
//!
//! The inbound worker (spec §5.5.4 step 8, ADR 0010) polls `inbox_queue`
//! every 5 s, processes entries in arrival order and retries a failed entry
//! after 1 min, 5 min, 15 min and 1 h, then marks it `failed` (5 attempts).
//! Handlers are idempotent: processing survives a crash after the `202`.
//!
//! | Activity | Behaviour |
//! |---|---|
//! | `Follow` to an active club or the relay | upsert `follower`, enqueue `Accept{object: embedded Follow}` as a `delivery_job` to the follower's personal inbox [Spec 7.5] |
//! | `Undo{Follow}` | delete the follower [Spec 7.5] |
//! | `Update` of an actor | update `remote_actor` if known |
//! | `Delete` of an actor by itself | delete its follower rows and `remote_actor` row |
//! | anything else | discard (receipt was already acknowledged with 202) |
//!
//! Spec: §5.5.1 Incoming activities, §5.5.4 step 8, §5.4.5 Activity ids, ADR 0010

use crate::db::actors::{find_actor_by_ap_id, find_actor_by_slug};
use crate::db::models::{Actor, Event};
use crate::db::queue::{
    delete_follower, delete_follower_by_activity, enqueue_delivery_job, list_due_inbox_items,
    mark_inbox_done, mark_inbox_retry, upsert_follower,
};
use crate::error::{Error, Result};
use crate::federation::remote_actor::{
    find_remote_actor, now_rfc3339, update_remote_actor, RemoteActorJson,
};
use crate::federation::FedData;
use crate::state::AppState;
use activitypub_federation::config::FederationConfig;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How many queue entries one worker run processes at most.
///
/// Spec: §5.5.4 step 8 (process in arrival order)
pub const BATCH_LIMIT: i64 = 100;

/// Runs forever: polls `inbox_queue` with the interval from
/// [`AppState::inbox_poll_ms`] and processes due entries in arrival order.
///
/// Spec: §5.5.4 step 8, ADR 0010
pub async fn run(federation: FederationConfig<AppState>) {
    loop {
        let ms = federation.inbox_poll_ms.load(Ordering::Relaxed);
        tokio::time::sleep(Duration::from_millis(ms)).await;
        let data = federation.to_request_data();
        match process_pending(&data).await {
            Ok(0) => {}
            Ok(n) => tracing::debug!(n, "inbox entries processed"),
            Err(err) => tracing::warn!(%err, "inbound worker run failed"),
        }
    }
}

/// Processes all due `inbox_queue` entries (arrival order); a failed entry is
/// retried after 1 min, 5 min, 15 min, 1 h, then `failed` (5 attempts).
/// Returns the number of processed entries.
///
/// Spec: §5.5.4 step 8, ADR 0010
pub async fn process_pending(data: &FedData) -> Result<usize> {
    let now = now_rfc3339();
    let items = list_due_inbox_items(&data.db, &now, BATCH_LIMIT).await?;
    let mut processed = 0;
    for item in items {
        match handle_inbound(&item.activity_json, item.target_actor_id, data).await {
            Ok(()) => {
                mark_inbox_done(&data.db, item.id).await?;
                processed += 1;
            }
            Err(err) => {
                let failed_attempts = item.attempts + 1;
                let delay = inbox_retry_delay(failed_attempts);
                let retry_at = add_seconds(&now, delay.as_secs() as i64);
                let failed = mark_inbox_retry(
                    &data.db,
                    item.id,
                    failed_attempts,
                    &retry_at,
                    &err.to_string(),
                )
                .await?;
                if failed {
                    tracing::warn!(id = item.id, %err, "inbox entry failed permanently");
                }
                processed += 1;
            }
        }
    }
    Ok(processed)
}

/// Delay before the next attempt after `failed_attempts` failed attempts:
/// 1 min, 5 min, 15 min, 1 h (then `failed` after the 5th attempt).
///
/// Spec: §5.5.4 step 8
pub fn inbox_retry_delay(failed_attempts: i64) -> Duration {
    match failed_attempts {
        1 => Duration::from_secs(60),
        2 => Duration::from_secs(5 * 60),
        3 => Duration::from_secs(15 * 60),
        _ => Duration::from_secs(60 * 60),
    }
}

/// Adds `secs` to an RFC 3339 timestamp (storage format, §5.3).
fn add_seconds(rfc3339: &str, secs: i64) -> String {
    let parsed = chrono::DateTime::parse_from_rfc3339(rfc3339)
        .map(|d| d.with_timezone(&chrono::Utc))
        .unwrap_or_else(|_| chrono::Utc::now());
    (parsed + chrono::Duration::seconds(secs))
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}

/// Processes one already verified, stored incoming activity (idempotent).
/// `target_actor_id` is the club inbox's actor, the relay, or `None` (shared
/// inbox); routing uses the activity's `object` (§5.5.2).
///
/// Spec: §5.5.1 Incoming activities, §5.5.4 step 8
pub async fn handle_inbound(
    activity_json: &str,
    _target_actor_id: Option<i64>,
    data: &FedData,
) -> Result<()> {
    let value: serde_json::Value = serde_json::from_str(activity_json)
        .map_err(|err| Error::BadRequest(format!("stored activity is not JSON: {err}")))?;
    let Some(activity_type) = value.get("type").and_then(|v| v.as_str()) else {
        return Ok(()); // discard
    };
    let actor = match value.get("actor") {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Object(o)) => o
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| Error::BadRequest("actor without id".to_owned()))?
            .to_owned(),
        _ => return Ok(()),
    };
    let activity_id = value
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_owned();
    match activity_type {
        "Follow" => handle_follow(&value, &actor, &activity_id, data).await,
        "Undo" => handle_undo(&value, &actor, data).await,
        "Update" => handle_update(&value, &actor, data).await,
        "Delete" => handle_delete(&value, &actor, data).await,
        _ => Ok(()), // discard: receipt was already acknowledged with 202
    }
}

/// `Follow` of an active local actor (club or relay): upsert the `follower`
/// row with the remote actor's inboxes, then enqueue `Accept{object:
/// <embedded Follow>}` as a `delivery_job` to the follower's personal
/// inbox [Spec 7.5].
///
/// Spec: §5.5.1 Follow, §5.4.5 (Accept id `{actor id}#accept-{random}`), §5.6
async fn handle_follow(
    activity: &serde_json::Value,
    actor: &str,
    activity_id: &str,
    data: &FedData,
) -> Result<()> {
    let object = match activity.get("object") {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Object(o)) => o
            .get("id")
            .and_then(|v| v.as_str())
            .map(|s| s.to_owned())
            .ok_or_else(|| Error::BadRequest("Follow without object id".to_owned()))?,
        _ => return Ok(()), // not addressed to us
    };
    let Some(local) = find_actor_by_ap_id(&data.db, &object).await? else {
        return Ok(()); // object is not a local actor
    };
    if local.status != "active" {
        return Ok(()); // only active clubs/relay accept follows
    }
    let Some(remote) = find_remote_actor(&data.db, actor).await? else {
        return Err(Error::NotFound); // actor must be cached from the receive path
    };
    upsert_follower(
        &data.db,
        local.id,
        &remote.id,
        Some(&remote.inbox),
        remote.shared_inbox.as_deref(),
        activity_id,
    )
    .await?;
    // Idempotency: a crash between enqueue and "done" must not send a second
    // Accept for the same Follow.
    let already_sent = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM delivery_job WHERE actor_id = ? AND inbox_url = ? AND payload LIKE ?",
    )
    .bind(local.id)
    .bind(&remote.inbox)
    .bind(format!("%\"id\":\"{activity_id}\"%"))
    .fetch_one(&data.db)
    .await?;
    if already_sent == 0 {
        let accept_id = accept_id(&local.ap_id);
        let accept = accept_follow(&local, activity);
        let payload = serde_json::to_string(&accept)
            .map_err(|err| Error::Internal(anyhow::anyhow!("serialize Accept: {err}")))?;
        enqueue_delivery_job(&data.db, local.id, &accept_id, &remote.inbox, &payload).await?;
    }
    Ok(())
}

/// `Undo{Follow}`: delete the follower row – either the embedded `Follow`'s
/// `object` names the local actor, or the `object` is the original Follow
/// activity id (we stored it as `follow_activity_id`) [Spec 7.5].
///
/// Spec: §5.5.1 Undo{Follow}
async fn handle_undo(activity: &serde_json::Value, actor: &str, data: &FedData) -> Result<()> {
    match activity.get("object") {
        Some(serde_json::Value::String(follow_id)) => {
            delete_follower_by_activity(&data.db, actor, follow_id).await?;
        }
        Some(serde_json::Value::Object(follow)) => {
            // Only `Undo{Follow}` removes a follower; e.g. `Undo{Block}` of a
            // club must not (§5.5.1).
            if follow.get("type").and_then(|v| v.as_str()) != Some("Follow") {
                return Ok(());
            }
            if let Some(local_ap) = follow.get("object").and_then(|v| v.as_str()) {
                if let Some(local) = find_actor_by_ap_id(&data.db, local_ap).await? {
                    delete_follower(&data.db, local.id, actor).await?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

/// `Update` of an actor: update `remote_actor` if known (embedded actor
/// JSON; a bare id carries nothing to update).
///
/// Spec: §5.5.1 Update of an actor
async fn handle_update(activity: &serde_json::Value, actor: &str, data: &FedData) -> Result<()> {
    if let Some(object) = activity.get("object") {
        if let Ok(json) = serde_json::from_value::<RemoteActorJson>(object.clone()) {
            if json.id.as_str() == actor {
                update_remote_actor(&data.db, &json).await?;
            }
        }
    }
    Ok(())
}

/// `Delete` of an actor by itself (`actor` = `object`): purge the sender's
/// follower rows and `remote_actor` row (also done by `Object::delete` on a
/// fetched 410).
///
/// Spec: §5.5.1 Delete, §5.5.4 step 6
async fn handle_delete(activity: &serde_json::Value, actor: &str, data: &FedData) -> Result<()> {
    let object_id = match activity.get("object") {
        Some(serde_json::Value::String(s)) => Some(s.clone()),
        Some(serde_json::Value::Object(o)) => {
            o.get("id").and_then(|v| v.as_str()).map(|s| s.to_owned())
        }
        _ => None,
    };
    if object_id.as_deref() == Some(actor) {
        crate::federation::remote_actor::delete_remote_actor(&data.db, actor).await?;
    }
    Ok(())
}

/// Creates `Accept{Follow}` answering a `Follow`, with the Follow embedded as
/// `object` and the id `{actor id}#accept-{random}` (§5.4.5) [Spec 7.5].
///
/// Spec: §5.5 Follow → Accept, §5.4.5 Activity ids
pub fn accept_follow(local: &Actor, follow: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": accept_id(&local.ap_id),
        "type": "Accept",
        "actor": local.ap_id,
        "object": follow,
        "to": [follow.get("actor").cloned().unwrap_or_default()],
    })
}

/// The `Accept` activity id: `{actor id}#accept-{random}` (§5.4.5).
///
/// Spec: §5.4.5 Activity ids
pub fn accept_id(actor_ap_id: &str) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{actor_ap_id}#accept-{nanos:x}{counter:x}")
}

// ---------------------------------------------------------------------------
// Outgoing activities (stubs until the features that create them are built)
// ---------------------------------------------------------------------------

/// Creates `Create{Event}` for a new event, addressed `to: Public`,
/// `cc: followers` [Spec 7.1.1].
///
/// Spec: §5.4 Event, §5.6 Delivery (AC-02)
pub fn create_event(_actor: &Actor, _event: &Event, _data: &FedData) -> Result<serde_json::Value> {
    Err(Error::NotImplemented("§5.6 Create{Event}"))
}

/// Creates `Update{Event}` when an event changes [Spec 7.3].
///
/// Spec: §5.6 Delivery (AC-06)
pub fn update_event(_actor: &Actor, _event: &Event, _data: &FedData) -> Result<serde_json::Value> {
    Err(Error::NotImplemented("§5.6 Update{Event}"))
}

/// Creates `Delete` with `Tombstone` when an event is deleted [Spec 7.4].
///
/// Spec: §5.6 Delivery (AC-06)
pub fn delete_event(_actor: &Actor, _event: &Event, _data: &FedData) -> Result<serde_json::Value> {
    Err(Error::NotImplemented("§5.6 Delete{Event}"))
}

/// Creates `Delete{Group}` when a club is deleted [Spec 7.4].
///
/// Spec: §5.6 Delivery
pub fn delete_group(_actor: &Actor, _data: &FedData) -> Result<serde_json::Value> {
    Err(Error::NotImplemented("§5.6 Delete{Group}"))
}

/// Creates `Announce{Event}` from the relay to its followers [Conv: Mobilizon].
///
/// Spec: §5.5 Follow to relay (AC-03)
pub fn relay_announce(
    _relay: &Actor,
    _event: &Event,
    _data: &FedData,
) -> Result<serde_json::Value> {
    Err(Error::NotImplemented("§5.5 Relay Announce"))
}

/// Finds the relay actor (for tests and the worker).
///
/// Spec: §5.4.2 Relay
pub async fn relay(data: &FedData) -> Result<Actor> {
    find_actor_by_slug(&data.db, "relay")
        .await?
        .ok_or(Error::NotFound)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_delays_match_spec() {
        assert_eq!(inbox_retry_delay(1), Duration::from_secs(60));
        assert_eq!(inbox_retry_delay(2), Duration::from_secs(5 * 60));
        assert_eq!(inbox_retry_delay(3), Duration::from_secs(15 * 60));
        assert_eq!(inbox_retry_delay(4), Duration::from_secs(60 * 60));
        assert_eq!(inbox_retry_delay(5), Duration::from_secs(60 * 60));
    }

    #[test]
    fn accept_id_is_actor_hash_accept_random() {
        let id = accept_id("https://vereine.example/v/tv-musterdorf");
        assert!(id.starts_with("https://vereine.example/v/tv-musterdorf#accept-"));
        assert_ne!(id, accept_id("https://vereine.example/v/tv-musterdorf"));
    }

    #[test]
    fn add_seconds_works() {
        assert_eq!(
            add_seconds("2026-12-14T10:00:00Z", 60),
            "2026-12-14T10:01:00Z"
        );
        assert_eq!(
            add_seconds("2026-12-14T23:59:30Z", 60),
            "2026-12-15T00:00:30Z"
        );
    }
}
