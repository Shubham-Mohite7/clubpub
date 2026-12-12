//! Activities: Verarbeitung eingehender und Erzeugung ausgehender Activities.
//!
//! Spec: §5.5 Eingehende Activities, §5.6 Zustellung

use crate::db::models::{Actor, Event};
use crate::error::{Error, Result};
use crate::federation::FedData;

/// Verarbeitet eine bereits verifizierte eingehende Activity asynchron nach der
/// Tabelle in Spec §5.5:
///
/// | Activity | Verhalten |
/// |---|---|
/// | `Follow` an Verein | `Accept`, Follower speichern [Spec 7.5] |
/// | `Follow` an Relay | `Accept`, danach Events per `Announce` [Konv] |
/// | `Undo{Follow}` | Follower entfernen [Spec 7.5] |
/// | `Create{Note}` mit Erwähnung/Antwort | Posteingang |
/// | `Like`, `Announce` | Zähler erhöhen |
/// | `Update{Person/Group/Service}` | Actor-Cache aktualisieren |
/// | `Delete` | Daten des Absenders löschen |
/// | `Flag` | Moderationsliste |
/// | alles andere | verwerfen (Eingang wurde bereits mit 202 bestätigt) |
///
/// Spec: §5.5 Eingehende Activities
pub async fn handle_inbound(_activity: serde_json::Value, _data: &FedData) -> Result<()> {
    Err(Error::NotImplemented("§5.5 Eingehende Activities"))
}

/// Erzeugt `Accept{Follow}` als Antwort auf ein `Follow` [Spec 7.5].
///
/// Spec: §5.5 Follow
pub fn accept_follow(
    _local: &Actor,
    _follow: &serde_json::Value,
    _data: &FedData,
) -> Result<serde_json::Value> {
    Err(Error::NotImplemented("§5.5 Follow → Accept"))
}

/// Erzeugt `Create{Event}` für einen neuen Termin, adressiert `to: Public`,
/// `cc: followers` [Spec 7.1.1].
///
/// Spec: §5.4 Termin, §5.6 Zustellung (AK-02)
pub fn create_event(_actor: &Actor, _event: &Event, _data: &FedData) -> Result<serde_json::Value> {
    Err(Error::NotImplemented("§5.6 Create{Event}"))
}

/// Erzeugt `Update{Event}` bei Änderung eines Termins [Spec 7.3].
///
/// Spec: §5.6 Zustellung (AK-06)
pub fn update_event(_actor: &Actor, _event: &Event, _data: &FedData) -> Result<serde_json::Value> {
    Err(Error::NotImplemented("§5.6 Update{Event}"))
}

/// Erzeugt `Delete` mit `Tombstone` beim Löschen eines Termins [Spec 7.4].
///
/// Spec: §5.6 Zustellung (AK-06)
pub fn delete_event(_actor: &Actor, _event: &Event, _data: &FedData) -> Result<serde_json::Value> {
    Err(Error::NotImplemented("§5.6 Delete{Event}"))
}

/// Erzeugt `Delete{Group}`, wenn ein Verein gelöscht wird [Spec 7.4].
///
/// Spec: §5.6 Zustellung
pub fn delete_group(_actor: &Actor, _data: &FedData) -> Result<serde_json::Value> {
    Err(Error::NotImplemented("§5.6 Delete{Group}"))
}

/// Erzeugt `Announce{Event}` vom Relay an seine Follower [Konv: Mobilizon].
///
/// Spec: §5.5 Follow an Relay (AK-03)
pub fn relay_announce(
    _relay: &Actor,
    _event: &Event,
    _data: &FedData,
) -> Result<serde_json::Value> {
    Err(Error::NotImplemented("§5.5 Relay Announce"))
}
