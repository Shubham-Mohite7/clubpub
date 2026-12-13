//! Activities: processing incoming and creating outgoing activities.
//!
//! Spec: §5.5 Incoming activities, §5.6 Delivery

use crate::db::models::{Actor, Event};
use crate::error::{Error, Result};
use crate::federation::FedData;

/// Processes an already verified incoming activity asynchronously, following
/// the table in spec §5.5:
///
/// | Activity | Behaviour |
/// |---|---|
/// | `Follow` to club | `Accept`, store follower [Spec 7.5] |
/// | `Follow` to relay | `Accept`, then events via `Announce` [Conv] |
/// | `Undo{Follow}` | Remove follower [Spec 7.5] |
/// | `Create{Note}` with mention/reply | Club inbox |
/// | `Like`, `Announce` | Increment counter |
/// | `Update{Person/Group/Service}` | Update actor cache |
/// | `Delete` | Delete the sender's data |
/// | `Flag` | Moderation list |
/// | anything else | Discard (receipt was already acknowledged with 202) |
///
/// Spec: §5.5 Incoming activities
pub async fn handle_inbound(_activity: serde_json::Value, _data: &FedData) -> Result<()> {
    Err(Error::NotImplemented("§5.5 Incoming activities"))
}

/// Creates `Accept{Follow}` in response to a `Follow` [Spec 7.5].
///
/// Spec: §5.5 Follow
pub fn accept_follow(
    _local: &Actor,
    _follow: &serde_json::Value,
    _data: &FedData,
) -> Result<serde_json::Value> {
    Err(Error::NotImplemented("§5.5 Follow → Accept"))
}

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
