//! WebFinger (RFC 7033) [Conv]: `acct:slug@domain` → actor URL.
//!
//! WebFinger is not part of ActivityPub; Mastodon uses it to resolve
//! `@tv-musterdorf@vereine.example` (spec §5.2, ADR 0007).
//!
//! **Status: stub.** The request is validated (400 on missing or malformed
//! `resource`, 404 for a foreign domain); resolving to an actor comes with
//! AC-01 and answers 404 until then.
//!
//! Spec: §5.2 URL scheme

use crate::error::{Error, Result};
use crate::federation::FedData;
use activitypub_federation::error::Error as FedError;
use activitypub_federation::fetch::webfinger::{extract_webfinger_name, WebFingerError};
use axum::extract::Query;
use axum::response::Response;
use serde::Deserialize;

/// Query parameters of `GET /.well-known/webfinger`.
#[derive(Debug, Deserialize)]
pub struct WebfingerQuery {
    pub resource: Option<String>,
}

/// `GET /.well-known/webfinger?resource=acct:slug@domain` [Conv].
///
/// Spec: §5.2 URL scheme (AC-01)
pub async fn webfinger(Query(query): Query<WebfingerQuery>, data: FedData) -> Result<Response> {
    let resource = query
        .resource
        .ok_or_else(|| Error::BadRequest("missing parameter resource".into()))?;
    let _slug = parse_resource(&resource, &data)?;
    // TODO(AC-01): look up the actor with this slug (kind = 'group',
    // status = 'active') or the relay and answer with
    // build_webfinger_response_with_type (Content-Type application/jrd+json).
    Err(Error::NotFound)
}

/// Validates `resource` and returns the slug.
///
/// - Missing `acct:` scheme or invalid name → 400 (RFC 7033 §4.2)
/// - Foreign domain → 404
fn parse_resource<'a>(resource: &'a str, data: &FedData) -> Result<&'a str> {
    extract_webfinger_name(resource, data).map_err(|err| match err {
        FedError::WebfingerResolveFailed(WebFingerError::WrongDomain) => Error::NotFound,
        _ => Error::BadRequest("resource must be acct:name@domain".into()),
    })
}
