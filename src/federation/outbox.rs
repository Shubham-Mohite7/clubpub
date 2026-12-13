//! Outbox and collections of a club.
//!
//! Spec: §5.2 URL scheme

use crate::db::actors::{count_followers, find_active_actor_by_slug};
use crate::db::models::Actor;
use crate::error::{Error, Result};
use crate::federation::{json_response, FedData, ACTIVITY_JSON};
use activitypub_federation::kinds::collection::OrderedCollectionType;
use activitypub_federation::protocol::context::WithContext;
use axum::extract::Path;
use axum::response::Response;
use serde::Serialize;
use url::Url;

/// AS2 `OrderedCollection` with only `id` and `totalItems` – deliberately no
/// `orderedItems`/`first` (privacy) [Spec 5.3 permits omitting the items].
///
/// Spec: §5.2 (`/v/{slug}/followers`, `/v/{slug}/following`)
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct CollectionInfo {
    #[serde(rename = "type")]
    kind: OrderedCollectionType,
    id: Url,
    total_items: i64,
}

/// `GET /v/{slug}/outbox` – outbox as `OrderedCollection`, paged
/// (`OrderedCollectionPage`) [Spec 5.1].
///
/// Spec: §5.2 URL scheme
pub async fn outbox(Path(_slug): Path<String>, _data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 Outbox"))
}

/// `GET /v/{slug}/followers` – only `totalItems`, no list (privacy),
/// answered as `application/activity+json`; 404 unless the club is `active`.
///
/// Spec: §5.2 URL scheme, §5.3 `follower`
pub async fn followers(Path(slug): Path<String>, data: FedData) -> Result<Response> {
    let actor = find_active_actor_by_slug(&data.db, &slug)
        .await?
        .ok_or(Error::NotFound)?;
    let total = count_followers(&data.db, actor.id).await?;
    collection_response(&actor, "/followers", total)
}

/// `GET /v/{slug}/following` – only `totalItems`; clubs follow nobody, so it
/// is always 0.
///
/// Spec: §5.2 URL scheme
pub async fn following(Path(slug): Path<String>, data: FedData) -> Result<Response> {
    let actor = find_active_actor_by_slug(&data.db, &slug)
        .await?
        .ok_or(Error::NotFound)?;
    collection_response(&actor, "/following", 0)
}

/// Builds the `OrderedCollection` response (`@context`, `type`, `id`,
/// `totalItems`) with `Content-Type: application/activity+json`.
///
/// Spec: §5.2 URL scheme
fn collection_response(actor: &Actor, suffix: &str, total_items: i64) -> Result<Response> {
    let id = Url::parse(&format!("{}{suffix}", actor.ap_id))
        .map_err(|err| Error::Internal(anyhow::anyhow!("invalid ap_id in database: {err}")))?;
    let collection = CollectionInfo {
        kind: OrderedCollectionType::OrderedCollection,
        id,
        total_items,
    };
    json_response(
        &WithContext::new(
            collection,
            serde_json::json!("https://www.w3.org/ns/activitystreams"),
        ),
        ACTIVITY_JSON,
    )
}
