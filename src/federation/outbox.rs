//! Outbox and collections of a club.
//!
//! Spec: §5.2 URL scheme

use crate::db::actors::count_followers;
use crate::db::models::Actor;
use crate::error::{Error, Result};
use crate::federation::actors::{club_access, ClubAccess};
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
/// (`OrderedCollectionPage`) [Spec 5.1]. Until built: `501` for an active
/// club; the §5.2 status table applies (404/403/410 for non-active).
///
/// Spec: §5.2 URL scheme + status table
pub async fn outbox(Path(slug): Path<String>, data: FedData) -> Result<Response> {
    match club_access(&data, &slug, None, false).await? {
        ClubAccess::Active(_) => Err(Error::NotImplemented("§5.2 Outbox")),
        ClubAccess::Denied(response) => Ok(response),
    }
}

/// `GET /v/{slug}/followers` – only `totalItems`, no list (privacy),
/// answered as `application/activity+json`. The §5.2 status table applies:
/// active `200`, unknown/pending/rejected `404`, suspended `403`, deleted
/// `410` with `Tombstone`.
///
/// Spec: §5.2 URL scheme + status table, §5.3 `follower`
pub async fn followers(Path(slug): Path<String>, data: FedData) -> Result<Response> {
    let actor = match club_access(&data, &slug, None, false).await? {
        ClubAccess::Active(actor) => actor,
        ClubAccess::Denied(response) => return Ok(response),
    };
    let total = count_followers(&data.db, actor.id).await?;
    collection_response(&actor, "/followers", total)
}

/// `GET /v/{slug}/following` – only `totalItems`; clubs follow nobody, so it
/// is always 0. The §5.2 status table applies as for `followers`.
///
/// Spec: §5.2 URL scheme + status table
pub async fn following(Path(slug): Path<String>, data: FedData) -> Result<Response> {
    let actor = match club_access(&data, &slug, None, false).await? {
        ClubAccess::Active(actor) => actor,
        ClubAccess::Denied(response) => return Ok(response),
    };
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
