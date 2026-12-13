//! Federation endpoints from spec §5.2: WebFinger [Conv], actor fetch with
//! content negotiation, followers/following collections, NodeInfo [Conv].

mod common;

use axum::http::{header, StatusCode};
use common::DOMAIN;

const ACTIVITY_JSON: &str = "application/activity+json";

/// Inserts the relay actor (`kind = 'relay'`, slug `relay`) directly.
///
/// Spec: §5.2 `/relay`, §5.3 `actor`
async fn insert_relay(app: &common::TestApp) {
    sqlx::query(
        "INSERT INTO actor (kind, slug, ap_id, name, status, private_key_pem, public_key_pem)
         VALUES ('relay', 'relay', ?, 'ClubPub Relay', 'active', 'PRIVATE', 'PUBLIC')",
    )
    .bind(format!("https://{DOMAIN}/relay"))
    .execute(&app.state.db)
    .await
    .expect("insert relay");
}

/// Spec: §5.2 WebFinger [Conv] – JRD (`application/jrd+json`) with `subject`
/// and a `self` link of type `application/activity+json` for an active club.
#[tokio::test]
async fn webfinger_returns_jrd_for_active_club() {
    let app = common::app().await;
    app.insert_club("tv-musterdorf", "TV Musterdorf 1890 e.V.", "active")
        .await;

    let response = app
        .get("/.well-known/webfinger?resource=acct:tv-musterdorf@vereine.example")
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/jrd+json"
    );
    let jrd = common::body_json(response).await;
    assert_eq!(jrd["subject"], "acct:tv-musterdorf@vereine.example");
    let links = jrd["links"].as_array().expect("links array");
    let self_link = links
        .iter()
        .find(|l| l["rel"] == "self")
        .expect("self link");
    assert_eq!(self_link["type"], ACTIVITY_JSON);
    assert_eq!(
        self_link["href"],
        format!("https://{DOMAIN}/v/tv-musterdorf")
    );
}

/// Spec: §5.2 WebFinger [Conv] – 404 for pending and suspended clubs.
#[tokio::test]
async fn webfinger_returns_404_for_pending_and_suspended_club() {
    let app = common::app().await;
    app.insert_club("pending-club", "Pending", "pending").await;
    app.insert_club("suspended-club", "Suspended", "suspended")
        .await;

    for slug in ["pending-club", "suspended-club"] {
        let response = app
            .get(&format!(
                "/.well-known/webfinger?resource=acct:{slug}@vereine.example"
            ))
            .await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{slug}");
    }
}

/// Spec: §5.2 WebFinger [Conv] – the relay actor (slug `relay`) is resolvable.
#[tokio::test]
async fn webfinger_resolves_relay_actor() {
    let app = common::app().await;
    insert_relay(&app).await;

    let response = app
        .get("/.well-known/webfinger?resource=acct:relay@vereine.example")
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    let jrd = common::body_json(response).await;
    assert_eq!(jrd["subject"], "acct:relay@vereine.example");
    let self_link = jrd["links"]
        .as_array()
        .expect("links array")
        .iter()
        .find(|l| l["rel"] == "self")
        .expect("self link");
    assert_eq!(self_link["type"], ACTIVITY_JSON);
    assert_eq!(self_link["href"], format!("https://{DOMAIN}/relay"));
}
