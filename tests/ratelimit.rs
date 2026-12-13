//! Integration tests for the inbox rate limits of spec §5.12: token bucket
//! per client IP, failed-signature ban, and `X-Forwarded-For` handling with
//! `trusted_proxies`. Counters are in memory only (§5.13).

mod common;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{header, Request, StatusCode};
use clubpub::Config;
use common::TestApp;
use std::net::{IpAddr, SocketAddr};

/// POST to an inbox with a peer address (`ConnectInfo`, as set by
/// `into_make_service_with_connect_info` in `main.rs`) and an optional
/// `X-Forwarded-For` header.
fn post_inbox(uri: &str, peer: &str, xff: Option<&str>) -> Request<Body> {
    let mut builder = Request::post(uri).header(header::CONTENT_TYPE, "application/activity+json");
    if let Some(xff) = xff {
        builder = builder.header("x-forwarded-for", xff);
    }
    let mut req = builder.body(Body::from("not json")).unwrap();
    let peer: IpAddr = peer.parse().unwrap();
    req.extensions_mut()
        .insert(ConnectInfo(SocketAddr::new(peer, 8080)));
    req
}

/// App with a small `[limits] inbox_per_minute_per_ip` so the test does not
/// need 61 requests.
async fn app_with_inbox_limit(limit: u32) -> (TestApp, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut config: Config = common::debug_config(dir.path());
    config.limits.inbox_per_minute_per_ip = limit;
    let app = common::app_with_config(config).await;
    (app, dir)
}

/// §5.12: the token bucket per client IP allows `inbox_per_minute_per_ip`
/// requests per minute; the next one gets `429` with `Retry-After`. Other
/// IPs are unaffected.
#[tokio::test]
async fn inbox_rate_limit_returns_429_with_retry_after() {
    let (app, _dir) = app_with_inbox_limit(5).await;
    let peer = "192.0.2.10";
    for i in 0..5 {
        let response = app.request(post_inbox("/inbox", peer, None)).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "request {i}");
    }
    let response = app.request(post_inbox("/inbox", peer, None)).await;
    assert_eq!(
        response.status(),
        StatusCode::TOO_MANY_REQUESTS,
        "6th request"
    );
    let retry_after = response
        .headers()
        .get(header::RETRY_AFTER)
        .expect("Retry-After header")
        .to_str()
        .unwrap()
        .parse::<u64>()
        .unwrap();
    assert!(retry_after >= 1, "Retry-After: {retry_after}");
    // A different client IP still has its own bucket.
    let response = app.request(post_inbox("/inbox", "192.0.2.11", None)).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

/// §5.12, §5.5.4 step 4: ten failed signature checks within 10 minutes ban
/// the client IP; further inbox requests get `429` (for 10 minutes) instead
/// of `401`.
#[tokio::test]
async fn failed_signature_checks_ban_the_ip_after_ten() {
    let app = common::debug_app().await;
    app.insert_club("tv-musterdorf", "TV Musterdorf", "active")
        .await;
    let follow = serde_json::json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": "https://mastodon.example/follows/1",
        "type": "Follow",
        "actor": "https://mastodon.example/users/alice",
        "object": "http://vereine.example/v/tv-musterdorf"
    })
    .to_string();
    let peer = "192.0.2.20";
    // Ten unsigned requests: 401 each (pipeline step 4).
    for i in 0..10 {
        let mut req = Request::post("/inbox")
            .header(header::CONTENT_TYPE, "application/activity+json")
            .body(Body::from(follow.clone()))
            .unwrap();
        req.extensions_mut()
            .insert(ConnectInfo(SocketAddr::new(peer.parse().unwrap(), 8080)));
        let response = app.request(req).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "request {i}");
    }
    // The 11th request is already answered 429 with Retry-After.
    let mut req = Request::post("/inbox")
        .header(header::CONTENT_TYPE, "application/activity+json")
        .body(Body::from(follow.clone()))
        .unwrap();
    req.extensions_mut()
        .insert(ConnectInfo(SocketAddr::new(peer.parse().unwrap(), 8080)));
    let response = app.request(req).await;
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(response.headers().contains_key(header::RETRY_AFTER));
    // The ban is per IP: another client still gets 401, not 429.
    let mut req = Request::post("/inbox")
        .header(header::CONTENT_TYPE, "application/activity+json")
        .body(Body::from(follow))
        .unwrap();
    req.extensions_mut().insert(ConnectInfo(SocketAddr::new(
        "192.0.2.21".parse().unwrap(),
        8080,
    )));
    let response = app.request(req).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

/// §5.12, §5.7.2: `X-Forwarded-For` is honoured only when the peer is in
/// `trusted_proxies` (default: `127.0.0.1`, `::1`); then the last untrusted
/// entry is the client IP.
#[tokio::test]
async fn x_forwarded_for_honoured_only_from_trusted_peer() {
    let (app, _dir) = app_with_inbox_limit(2).await;
    let trusted = "127.0.0.1";
    let untrusted = "192.0.2.10";
    let forwarded = "203.0.113.7";

    // Untrusted peer: the X-Forwarded-For header is ignored, requests count
    // against the peer address.
    for i in 0..2 {
        let response = app
            .request(post_inbox("/inbox", untrusted, Some(forwarded)))
            .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "request {i}");
    }
    // The forwarded address still has a full bucket: a trusted peer with
    // that XFF entry is not limited by the untrusted peer's requests.
    let response = app
        .request(post_inbox("/inbox", trusted, Some(forwarded)))
        .await;
    assert_eq!(
        response.status(),
        StatusCode::BAD_REQUEST,
        "XFF ignored for untrusted peer"
    );

    // Trusted peer: X-Forwarded-For is honoured – the forwarded address now
    // has one token left, then 429.
    let response = app
        .request(post_inbox("/inbox", trusted, Some(forwarded)))
        .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let response = app
        .request(post_inbox("/inbox", trusted, Some(forwarded)))
        .await;
    assert_eq!(
        response.status(),
        StatusCode::TOO_MANY_REQUESTS,
        "forwarded IP is limited"
    );
    // A different forwarded address has its own bucket.
    let response = app
        .request(post_inbox("/inbox", trusted, Some("198.51.100.9")))
        .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    // The trusted peer itself (no XFF) has its own bucket.
    let response = app.request(post_inbox("/inbox", trusted, None)).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
