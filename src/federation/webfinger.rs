//! WebFinger (RFC 7033) [Conv]: `acct:slug@domain` → actor URL.
//!
//! WebFinger is not part of ActivityPub; Mastodon uses it to resolve
//! `@tv-musterdorf@vereine.example` (spec §5.2, ADR 0007).
//!
//! Spec: §5.2 URL scheme

use crate::db::actors::find_active_actor_by_slug;
use crate::error::{Error, Result};
use crate::federation::FedData;
use activitypub_federation::error::Error as FedError;
use activitypub_federation::fetch::webfinger::{
    build_webfinger_response_with_type, extract_webfinger_name, WebFingerError,
    WEBFINGER_CONTENT_TYPE,
};
use axum::extract::Query;
use axum::http::header;
use axum::response::{IntoResponse, Json, Response};
use serde::Deserialize;
use url::Url;

/// Query parameters of `GET /.well-known/webfinger`.
#[derive(Debug, Deserialize)]
pub struct WebfingerQuery {
    pub resource: Option<String>,
}

/// `GET /.well-known/webfinger?resource=acct:slug@domain` [Conv].
///
/// Answers with a JRD (`application/jrd+json`): `subject` plus a `self`
/// link of type `application/activity+json` pointing to the actor's ap_id.
/// The relay (slug `relay`) is resolvable as well. 404 for unknown, pending
/// or suspended actors and foreign domains; 400 for a malformed `resource`.
///
/// Spec: §5.2 URL scheme (AC-01)
pub async fn webfinger(Query(query): Query<WebfingerQuery>, data: FedData) -> Result<Response> {
    let resource = query
        .resource
        .ok_or_else(|| Error::BadRequest("missing parameter resource".into()))?;
    let slug = parse_resource(&resource, &data)?;
    let actor = find_active_actor_by_slug(&data.db, slug)
        .await?
        .ok_or(Error::NotFound)?;
    let url = Url::parse(&actor.ap_id)
        .map_err(|err| Error::Internal(anyhow::anyhow!("invalid ap_id in database: {err}")))?;
    // AS2 actor type as link property [Conv].
    let kind = match actor.kind.as_str() {
        "relay" => "Application",
        _ => "Group",
    };
    let jrd = build_webfinger_response_with_type(resource, vec![(url, Some(kind))]);
    Ok((
        [(header::CONTENT_TYPE, WEBFINGER_CONTENT_TYPE.clone())],
        Json(jrd),
    )
        .into_response())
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
