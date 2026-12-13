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
    extract_webfinger_name, WebFingerError, Webfinger, WebfingerLink, WEBFINGER_CONTENT_TYPE,
};
use activitypub_federation::FEDERATION_CONTENT_TYPE;
use axum::extract::Query;
use axum::http::header;
use axum::response::{IntoResponse, Json, Response};
use serde::Deserialize;
use std::collections::HashMap;
use url::Url;

/// Query parameters of `GET /.well-known/webfinger`.
#[derive(Debug, Deserialize)]
pub struct WebfingerQuery {
    pub resource: Option<String>,
}

/// `GET /.well-known/webfinger?resource=acct:slug@domain` [Conv].
///
/// Answers with a JRD (`application/jrd+json`): `subject` plus two links –
/// `self` with `type` exactly `application/activity+json` pointing to the
/// actor's ap_id, and `http://webfinger.net/rel/profile-page` (`text/html`)
/// pointing to the web UI URL (club page, or `[web] base_url` for the relay).
/// The relay (slug `relay`) resolves as `acct:relay@domain`. 404 for unknown,
/// pending, suspended, rejected or deleted actors and foreign domains; 400
/// for a malformed `resource`.
///
/// Spec: §5.2 URL scheme (AC-01, AC-11)
pub async fn webfinger(Query(query): Query<WebfingerQuery>, data: FedData) -> Result<Response> {
    let resource = query
        .resource
        .ok_or_else(|| Error::BadRequest("missing parameter resource".into()))?;
    let slug = parse_resource(&resource, &data)?;
    let actor = find_active_actor_by_slug(&data.db, slug)
        .await?
        .ok_or(Error::NotFound)?;
    let ap_id = Url::parse(&actor.ap_id)
        .map_err(|err| Error::Internal(anyhow::anyhow!("invalid ap_id in database: {err}")))?;
    // Web UI URL: club page template, or base_url for the relay (ADR 0009).
    let profile_href = if actor.kind == "relay" {
        data.config.web_base_url()
    } else {
        data.config.web_club_url(&actor.slug)
    };
    let profile_url = Url::parse(&profile_href)
        .map_err(|err| Error::Internal(anyhow::anyhow!("invalid web url: {err}")))?;
    // AS2 actor type as link property [Conv].
    let kind = match actor.kind.as_str() {
        "relay" => "Application",
        _ => "Group",
    };
    let type_property: Url = "https://www.w3.org/ns/activitystreams#type"
        .parse()
        .map_err(|err| Error::Internal(anyhow::anyhow!("invalid property url: {err}")))?;
    let jrd = Webfinger {
        subject: resource,
        links: vec![
            WebfingerLink {
                rel: Some("self".to_owned()),
                kind: Some(FEDERATION_CONTENT_TYPE.to_owned()),
                href: Some(ap_id),
                template: None,
                properties: HashMap::from([(type_property, kind.to_owned())]),
            },
            WebfingerLink {
                rel: Some("http://webfinger.net/rel/profile-page".to_owned()),
                kind: Some("text/html".to_owned()),
                href: Some(profile_url),
                template: None,
                properties: HashMap::new(),
            },
        ],
        aliases: vec![],
        properties: Default::default(),
    };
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
