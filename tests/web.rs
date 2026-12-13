//! Scaffold tests: health endpoint, WebFinger stub, home page, static files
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

/// Spec: §5.2 `GET /`
#[tokio::test]
async fn home_page_contains_map() {
    let app = common::app().await;
    let response = app.get("/").await;
    assert_eq!(response.status(), StatusCode::OK);
    let html = common::body_string(response).await;
    assert!(html.contains(r#"id="map""#));
    assert!(html.contains("/static/vendor/maplibre-gl.js"));
}

/// Spec: §5.2 `/static/…`, ADR 0006
#[tokio::test]
async fn static_files_are_served() {
    let app = common::app().await;
    let response = app.get("/static/css/style.css").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "text/css");

    let response = app.get("/static/doesnotexist.js").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

/// Spec: §5.2 `/tiles/saarland.pmtiles` – 404 without a tile file (ADR 0006)
#[tokio::test]
async fn missing_tile_file_returns_404() {
    let app = common::app().await;
    let response = app.get("/tiles/saarland.pmtiles").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

/// Endpoints from spec §5.2 that are not built yet answer 501 instead of 404,
/// so it stays visible that they are planned.
#[tokio::test]
async fn stubs_return_501() {
    let app = common::app().await;
    for uri in [
        "/v/tv-musterdorf",
        "/v/tv-musterdorf.ics",
        "/v/tv-musterdorf.rss",
        "/v/tv-musterdorf/outbox",
        "/v/tv-musterdorf/followers",
        "/v/tv-musterdorf/following",
        "/relay",
        "/e/00000000-0000-0000-0000-000000000000",
        "/n/00000000-0000-0000-0000-000000000000",
        "/termine.ics",
        "/karte.geojson",
        "/.well-known/nodeinfo",
        "/nodeinfo/2.1",
    ] {
        let response = app.get(uri).await;
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED, "{uri}");
    }
}
