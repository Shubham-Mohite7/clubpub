//! Scaffold tests: health endpoint, WebFinger errors, headless-backend paths
//! and endpoints not built yet.

mod common;

use axum::http::StatusCode;

/// Spec: §5.2 `GET /healthz`
#[tokio::test]
async fn healthz_returns_ok() {
    let app = common::app().await;
    let response = app.get("/healthz").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(common::body_string(response).await, "ok");
}

/// Spec: §5.2 WebFinger [Conv] – missing parameter (RFC 7033 §4.2)
#[tokio::test]
async fn webfinger_without_resource_returns_400() {
    let app = common::app().await;
    let response = app.get("/.well-known/webfinger").await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

/// Spec: §5.2 WebFinger [Conv] – not an `acct:` URI
#[tokio::test]
async fn webfinger_with_invalid_resource_returns_400() {
    let app = common::app().await;
    let response = app
        .get("/.well-known/webfinger?resource=https://vereine.example/v/x")
        .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

/// Spec: §5.2 WebFinger [Conv] – foreign domain
#[tokio::test]
async fn webfinger_for_foreign_domain_returns_404() {
    let app = common::app().await;
    let response = app
        .get("/.well-known/webfinger?resource=acct:tv-musterdorf@other.example")
        .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

/// Spec: §5.2 WebFinger [Conv] – unknown club
#[tokio::test]
async fn webfinger_for_unknown_club_returns_404() {
    let app = common::app().await;
    let response = app
        .get("/.well-known/webfinger?resource=acct:doesnotexist@vereine.example")
        .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

/// ADR 0009, §2.2 – the backend is headless and serves no HTML, static files
/// or tile file; those paths belong to the web UI deployment and answer 404
/// here.
#[tokio::test]
async fn html_and_static_paths_return_404() {
    let app = common::app().await;
    for uri in ["/", "/static/css/style.css", "/tiles/saarland.pmtiles"] {
        let response = app.get(uri).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{uri}");
    }
}

/// Endpoints from spec §5.2 that are not built yet answer 501 instead of 404,
/// so it stays visible that they are planned.
#[tokio::test]
async fn stubs_return_501() {
    let app = common::app().await;
    // An active club exists, so the feed routes reach their stubs; for
    // non-active clubs the §5.2 status table answers 404 first. The outbox
    // is implemented now (§5.4.5) and answers 200 for an active club.
    app.insert_club("tv-musterdorf", "TV Musterdorf", "active")
        .await;
    for uri in ["/v/tv-musterdorf.rss", "/termine.rss"] {
        let response = app.get(uri).await;
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED, "{uri}");
    }

    // /e/{uuid}, /n/{uuid} and /v/{slug}/outbox are implemented now: unknown
    // uuid → 404 (§5.2 status table); the outbox of the active club → 200.
    let response = app.get("/e/00000000-0000-0000-0000-000000000000").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let response = app.get("/n/00000000-0000-0000-0000-000000000000").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let response = app.get("/v/tv-musterdorf/outbox").await;
    assert_eq!(response.status(), StatusCode::OK);
    // /karte.geojson (§5.9.3) and the iCal feeds (§5.9.4) are implemented now.
    for uri in ["/karte.geojson", "/termine.ics", "/v/tv-musterdorf.ics"] {
        let response = app.get(uri).await;
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
    }
}
