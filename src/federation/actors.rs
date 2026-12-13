//! Local actors: club as `Group` and the relay actor.
//!
//! Spec: §5.2 URL scheme, §5.4 Outgoing objects

use crate::db::actors::find_actor_by_slug;
use crate::db::models::Actor;
use crate::error::{Error, Result};
use crate::federation::{FedData, ACTIVITY_JSON};
use activitypub_federation::http_signatures::{generate_actor_keypair, Keypair};
use activitypub_federation::kinds::actor::{ApplicationType, GroupType};
use activitypub_federation::kinds::object::{PlaceType, TombstoneType};
use activitypub_federation::protocol::context::WithContext;
use activitypub_federation::protocol::public_key::PublicKey;
use axum::extract::Path;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use serde::{Deserialize, Serialize};
use url::Url;

/// Generates an RSA 2048 key pair (PEM) for a new actor, used for HTTP
/// Signatures [Conv].
///
/// Spec: §5.3 `actor` (`private_key_pem`, `public_key_pem`), §5.5 HTTP
/// Signatures [Conv]
pub fn generate_keypair() -> Result<Keypair> {
    generate_actor_keypair().map_err(Error::Federation)
}

/// AS2 representation of a club as `Group` [Spec].
///
/// Fields follow the example in spec §5.4. `publicKey` is required for HTTP
/// Signatures [Conv].
///
/// Spec: §5.4 Outgoing objects – club
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    #[serde(rename = "type")]
    pub kind: GroupType,
    pub id: Url,
    pub preferred_username: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub inbox: Url,
    pub outbox: Url,
    pub followers: Url,
    pub endpoints: Endpoints,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::federation::objects::Place>,
    pub public_key: PublicKey,
}

/// `endpoints` of an actor [Spec 4.1].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Endpoints {
    /// Shared inbox [Spec 7.1.3].
    pub shared_inbox: Url,
}

/// AS2 representation of the relay actor for Mobilizon instances [Conv].
///
/// Spec: §5.2 (`/relay`), §5.5 Follow to relay
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Relay {
    #[serde(rename = "type")]
    pub kind: ApplicationType,
    pub id: Url,
    pub preferred_username: String,
    pub inbox: Url,
    pub outbox: Url,
    pub followers: Url,
    pub endpoints: Endpoints,
    pub public_key: PublicKey,
}

/// `GET /v/{slug}` – club per the status table of spec §5.2 [Spec 3.2]:
/// AS2 `Accept` → `200` Group JSON for an active club, `410` with `Tombstone`
/// for suspended/deleted; any other `Accept` → `303 See Other` to the web
/// UI club URL (ADR 0009: the backend serves no HTML); unknown, pending or
/// rejected → `404` for both. Also dispatches `GET /v/{slug}.ics` and
/// `GET /v/{slug}.rss` to the feeds, because axum 0.7 route patterns cannot
/// match segment suffixes.
///
/// Spec: §5.2 URL scheme (AC-18), §5.4 Outgoing objects – club
pub async fn club(Path(slug): Path<String>, headers: HeaderMap, data: FedData) -> Result<Response> {
    if let Some(slug) = slug.strip_suffix(".ics") {
        return crate::web::routes::club_ical(slug, &data).await;
    }
    if let Some(slug) = slug.strip_suffix(".rss") {
        return crate::web::routes::club_rss(slug, &data).await;
    }
    let actor = find_actor_by_slug(&data.db, &slug)
        .await?
        .ok_or(Error::NotFound)?;
    match actor.status.as_str() {
        "active" => {
            if accepts_activity_json(&headers) {
                let group = group_from_actor(&actor, &data.config)?;
                // @context per spec §5.4: AS2 plus the security context for publicKey.
                let context = serde_json::json!([
                    "https://www.w3.org/ns/activitystreams",
                    "https://w3id.org/security/v1"
                ]);
                crate::federation::json_response(&WithContext::new(group, context), ACTIVITY_JSON)
            } else {
                // ADR 0009: browsers get 303 to the web UI club page
                // ([web] club). (In axum 0.7, `Redirect::to` is 303.)
                Ok(Redirect::to(&data.config.web_club_url(&actor.slug)).into_response())
            }
        }
        "suspended" | "deleted" => {
            if accepts_activity_json(&headers) {
                tombstone_response(&actor)
            } else {
                Ok(Redirect::to(&data.config.web_club_url(&actor.slug)).into_response())
            }
        }
        // pending, rejected → 404 for AS2 and browser alike (§5.2).
        _ => Err(Error::NotFound),
    }
}

/// AS2 `Tombstone` for a suspended or deleted club, answered with
/// `410 Gone` and `Content-Type: application/activity+json`.
/// [Conv: Mobilizon re-fetches a deleted object and deletes its copy only
/// on 410/404]. `deleted` is omitted: the actor row keeps no deletion
/// timestamp.
///
/// Spec: §5.2 status table
fn tombstone_response(actor: &Actor) -> Result<Response> {
    #[derive(Serialize)]
    struct Tombstone {
        #[serde(rename = "type")]
        kind: TombstoneType,
        id: String,
        #[serde(rename = "formerType")]
        former_type: &'static str,
    }
    let tombstone = Tombstone {
        kind: TombstoneType::Tombstone,
        id: actor.ap_id.clone(),
        former_type: "Group",
    };
    let mut response = crate::federation::json_response(
        &WithContext::new(
            tombstone,
            serde_json::json!("https://www.w3.org/ns/activitystreams"),
        ),
        ACTIVITY_JSON,
    )?;
    *response.status_mut() = StatusCode::GONE;
    Ok(response)
}

/// Content negotiation per spec §5.2 [Spec 3.2]: AS2 JSON if the `Accept`
/// header contains `application/activity+json` or the AS2 `ld+json` profile,
/// otherwise a browser request (303 to the web UI, ADR 0009).
pub fn accepts_activity_json(headers: &HeaderMap) -> bool {
    let Some(accept) = headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    accept.contains(ACTIVITY_JSON)
        || accept.contains("application/ld+json; profile=\"https://www.w3.org/ns/activitystreams\"")
}

/// Builds the AS2 `Group` object of a club actor per spec §5.4 [Spec].
/// `location` is a `Place` only if the actor has coordinates; `publicKey`
/// with `id` = `{ap_id}#main-key` is required for HTTP Signatures [Conv].
/// `endpoints.sharedInbox` is `{base_url}/inbox` [Spec 7.1.3].
///
/// Spec: §5.4 Outgoing objects – club, §5.2 URL scheme
pub fn group_from_actor(actor: &Actor, config: &crate::config::Config) -> Result<Group> {
    let ap_id = actor_url(actor, "")?;
    let shared_inbox = Url::parse(&format!("{}/inbox", config.base_url()))
        .map_err(|err| Error::Internal(anyhow::anyhow!("invalid base_url: {err}")))?;
    let summary = if actor.summary.is_empty() {
        None
    } else {
        Some(actor.summary.clone())
    };
    let location = match (actor.lat, actor.lon) {
        (Some(lat), Some(lon)) => Some(crate::federation::objects::Place {
            kind: PlaceType::Place,
            name: actor.locality.clone().unwrap_or_else(|| actor.name.clone()),
            latitude: Some(lat),
            longitude: Some(lon),
            address: None,
        }),
        _ => None,
    };
    Ok(Group {
        kind: GroupType::Group,
        id: ap_id.clone(),
        preferred_username: actor.slug.clone(),
        name: actor.name.clone(),
        summary,
        inbox: actor_url(actor, "/inbox")?,
        outbox: actor_url(actor, "/outbox")?,
        followers: actor_url(actor, "/followers")?,
        endpoints: Endpoints { shared_inbox },
        location,
        public_key: PublicKey {
            id: format!("{ap_id}#main-key"),
            owner: ap_id,
            public_key_pem: actor.public_key_pem.clone(),
        },
    })
}

/// Parses `{ap_id}{suffix}` into a `Url` (ap_id comes from our own database).
fn actor_url(actor: &Actor, suffix: &str) -> Result<Url> {
    Url::parse(&format!("{}{suffix}", actor.ap_id))
        .map_err(|err| Error::Internal(anyhow::anyhow!("invalid ap_id in database: {err}")))
}

/// `GET /relay` – relay actor as AS2 JSON [Conv].
///
/// Spec: §5.2 URL scheme, §5.5 Follow to relay
pub async fn relay(_data: FedData) -> Result<Response> {
    Err(Error::NotImplemented("§5.2 GET /relay"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Spec: §5.3, §5.5 [Conv] – RSA 2048 key pair in PEM format.
    #[test]
    fn generate_keypair_returns_rsa2048_pem() {
        let keypair = generate_keypair().unwrap();
        assert!(keypair
            .private_key
            .starts_with("-----BEGIN PRIVATE KEY-----"));
        assert!(keypair.public_key.starts_with("-----BEGIN PUBLIC KEY-----"));
        // RSA 2048: SPKI PEM body is ~392 base64 characters.
        let body: String = keypair
            .public_key
            .lines()
            .filter(|l| !l.starts_with("-----"))
            .collect();
        assert!(
            (380..=400).contains(&body.len()),
            "unexpected public key length: {}",
            body.len()
        );
    }
}
