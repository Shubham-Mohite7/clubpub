//! WebFinger (RFC 7033) [Konv]: `acct:slug@domain` → Actor-URL.
//!
//! WebFinger ist kein Teil von ActivityPub; Mastodon nutzt es, um
//! `@tv-musterdorf@vereine.example` aufzulösen (Spec §5.2, ADR 0007).
//!
//! **Stand: Stub.** Die Anfrage wird geprüft (400 bei fehlendem oder
//! fehlerhaftem `resource`, 404 bei fremder Domain); die Auflösung auf einen
//! Actor folgt mit AK-01 und antwortet bis dahin mit 404.
//!
//! Spec: §5.2 URL-Schema

use crate::error::{Error, Result};
use crate::federation::FedData;
use activitypub_federation::error::Error as FedError;
use activitypub_federation::fetch::webfinger::{extract_webfinger_name, WebFingerError};
use axum::extract::Query;
use axum::response::Response;
use serde::Deserialize;

/// Query-Parameter von `GET /.well-known/webfinger`.
#[derive(Debug, Deserialize)]
pub struct WebfingerQuery {
    pub resource: Option<String>,
}

/// `GET /.well-known/webfinger?resource=acct:slug@domain` [Konv].
///
/// Spec: §5.2 URL-Schema (AK-01)
pub async fn webfinger(Query(query): Query<WebfingerQuery>, data: FedData) -> Result<Response> {
    let resource = query
        .resource
        .ok_or_else(|| Error::BadRequest("Parameter resource fehlt".into()))?;
    let _slug = parse_resource(&resource, &data)?;
    // TODO(AK-01): Actor mit diesem Slug (kind = 'group', status = 'active')
    // bzw. den Relay suchen und mit build_webfinger_response_with_type
    // antworten (Content-Type application/jrd+json).
    Err(Error::NotFound)
}

/// Prüft `resource` und liefert den Slug.
///
/// - Fehlendes `acct:`-Schema oder ungültiger Name → 400 (RFC 7033 §4.2)
/// - Fremde Domain → 404
fn parse_resource<'a>(resource: &'a str, data: &FedData) -> Result<&'a str> {
    extract_webfinger_name(resource, data).map_err(|err| match err {
        FedError::WebfingerResolveFailed(WebFingerError::WrongDomain) => Error::NotFound,
        _ => Error::BadRequest("resource muss acct:name@domain sein".into()),
    })
}
