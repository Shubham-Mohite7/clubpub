//! Tests für das Gerüst: Health-Endpoint, WebFinger-Stub, Startseite,
//! statische Dateien und noch nicht gebaute Endpunkte.

mod common;

use axum::http::StatusCode;

/// Spec: §5.2 `GET /healthz`
#[tokio::test]
async fn healthz_antwortet_ok() {
    let app = common::app().await;
    let response = app.get("/healthz").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(common::body_string(response).await, "ok");
}

/// Spec: §5.2 WebFinger [Konv] – fehlender Parameter (RFC 7033 §4.2)
#[tokio::test]
async fn webfinger_ohne_resource_ergibt_400() {
    let app = common::app().await;
    let response = app.get("/.well-known/webfinger").await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

/// Spec: §5.2 WebFinger [Konv] – kein `acct:`-URI
#[tokio::test]
async fn webfinger_mit_ungueltiger_resource_ergibt_400() {
    let app = common::app().await;
    let response = app
        .get("/.well-known/webfinger?resource=https://vereine.example/v/x")
        .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

/// Spec: §5.2 WebFinger [Konv] – fremde Domain
#[tokio::test]
async fn webfinger_fuer_fremde_domain_ergibt_404() {
    let app = common::app().await;
    let response = app
        .get("/.well-known/webfinger?resource=acct:tv-musterdorf@andere.example")
        .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

/// Spec: §5.2 WebFinger [Konv] – unbekannter Verein
#[tokio::test]
async fn webfinger_fuer_unbekannten_verein_ergibt_404() {
    let app = common::app().await;
    let response = app
        .get("/.well-known/webfinger?resource=acct:gibtsnicht@vereine.example")
        .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

/// Spec: §5.2 `GET /`
#[tokio::test]
async fn startseite_enthaelt_karte() {
    let app = common::app().await;
    let response = app.get("/").await;
    assert_eq!(response.status(), StatusCode::OK);
    let html = common::body_string(response).await;
    assert!(html.contains(r#"id="map""#));
    assert!(html.contains("/static/vendor/maplibre-gl.js"));
}

/// Spec: §5.2 `/static/…`, ADR 0006
#[tokio::test]
async fn statische_dateien_werden_ausgeliefert() {
    let app = common::app().await;
    let response = app.get("/static/css/style.css").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "text/css");

    let response = app.get("/static/gibtsnicht.js").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

/// Spec: §5.2 `/tiles/saarland.pmtiles` – ohne Kachel-Datei 404 (ADR 0006)
#[tokio::test]
async fn fehlende_kachel_datei_ergibt_404() {
    let app = common::app().await;
    let response = app.get("/tiles/saarland.pmtiles").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

/// Noch nicht gebaute Endpunkte aus Spec §5.2 antworten mit 501 statt 404,
/// damit sichtbar bleibt, dass sie vorgesehen sind.
#[tokio::test]
async fn stubs_antworten_mit_501() {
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
