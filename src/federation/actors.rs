//! Local actors: club as `Group` and the relay actor.
//!
//! Spec: §5.2 URL scheme, §5.4 Outgoing objects

use crate::error::{Error, Result};
use crate::federation::FedData;
use activitypub_federation::http_signatures::{generate_actor_keypair, Keypair};
use activitypub_federation::kinds::actor::{ApplicationType, GroupType};
use activitypub_federation::protocol::public_key::PublicKey;
use axum::extract::Path;
use axum::response::Response;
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
    #[serde(default)]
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

/// `GET /v/{slug}` – club as HTML or AS2 JSON via content negotiation.
/// Also dispatches `GET /v/{slug}.ics` and `GET /v/{slug}.rss` to the feeds,
/// because axum 0.7 route patterns cannot match segment suffixes.
///
/// Spec: §5.2 URL scheme, §5.4 Outgoing objects – club
pub async fn club(Path(slug): Path<String>, data: FedData) -> Result<Response> {
    if let Some(slug) = slug.strip_suffix(".ics") {
        return crate::web::routes::club_ical(slug, &data).await;
    }
    if let Some(slug) = slug.strip_suffix(".rss") {
        return crate::web::routes::club_rss(slug, &data).await;
    }
    Err(Error::NotImplemented("§5.2 GET /v/{slug}"))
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
