//! Akzeptanzkriterien aus Spec §5.8 – je Kriterium ein Test.
//!
//! Alle Tests sind `#[ignore]`, bis das Feature gebaut ist (CLAUDE.md:
//! erst Spec, dann Test, dann Code). Offene Kriterien anzeigen mit:
//!
//! ```text
//! cargo test --test acceptance -- --ignored
//! ```
//!
//! Wo ein Kriterium einen fremden Server (Mastodon, Mobilizon) voraussetzt,
//! wird dieser im Test durch einen lokalen Fake-Server ersetzt, der Inbox-
//! Anfragen entgegennimmt bzw. signierte Activities schickt. Diese Teile sind
//! mit `todo!` markiert und werden zusammen mit dem Feature geschrieben.

mod common;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};

const ACTIVITY_JSON: &str = "application/activity+json";

/// AK-01: Ein Mastodon-Konto findet `@tv-musterdorf@vereine.example` per Suche
/// und kann folgen.
///
/// Spec: §5.8 AK-01, §5.2 (WebFinger [Konv], `/v/{slug}`), §5.4, §5.5 Follow
#[tokio::test]
#[ignore = "Spec §5.8 AK-01 – Feature F-01 noch nicht gebaut"]
async fn ak01_mastodon_findet_verein_per_suche_und_kann_folgen() {
    let app = common::app().await;
    app.insert_verein("tv-musterdorf", "TV Musterdorf 1890 e.V.", "active")
        .await;

    // Suche: WebFinger löst acct:tv-musterdorf@vereine.example auf [Konv].
    let response = app
        .get("/.well-known/webfinger?resource=acct:tv-musterdorf@vereine.example")
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    let jrd = common::body_json(response).await;
    assert_eq!(jrd["subject"], "acct:tv-musterdorf@vereine.example");
    let self_link = jrd["links"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["rel"] == "self")
        .expect("self-Link");
    assert_eq!(self_link["type"], ACTIVITY_JSON);
    assert_eq!(self_link["href"], "https://vereine.example/v/tv-musterdorf");

    // Actor abrufen: Group nach Spec §5.4 [Spec].
    let response = app
        .request(
            Request::get("/v/tv-musterdorf")
                .header(header::ACCEPT, ACTIVITY_JSON)
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    let group = common::body_json(response).await;
    assert_eq!(group["type"], "Group");
    assert_eq!(group["preferredUsername"], "tv-musterdorf");
    assert_eq!(
        group["endpoints"]["sharedInbox"],
        "https://vereine.example/inbox"
    );
    assert!(group["publicKey"]["publicKeyPem"].is_string());

    // Folgen: signiertes Follow eines Fake-Mastodon-Kontos → 202, danach
    // Accept{Follow} in dessen Inbox, Follower gespeichert.
    todo!("Fake-Mastodon-Server: signiertes Follow senden, Accept empfangen (§5.5)");
}

/// AK-02: Ein neuer Termin erscheint innerhalb von einer Minute in der
/// Mastodon-Timeline des Followers, mit Datum und Ort im Text.
///
/// Spec: §5.8 AK-02, §5.4 Termin, §5.6 Zustellung
#[tokio::test]
#[ignore = "Spec §5.8 AK-02 – Features F-02 und Zustellung noch nicht gebaut"]
async fn ak02_neuer_termin_erscheint_binnen_einer_minute_mit_datum_und_ort() {
    todo!(
        "Fake-Mastodon-Inbox als Follower eintragen, Termin anlegen, \
         Create{{Event}} binnen 60 s empfangen; content enthält Datum und Ort, \
         to: Public, cc: followers (§5.4, §5.6)"
    );
}

/// AK-03: Eine Mobilizon-Instanz folgt dem Relay und listet den Termin
/// öffentlich.
///
/// Spec: §5.8 AK-03, §5.2 `/relay`, §5.5 Follow an Relay [Konv]
#[tokio::test]
#[ignore = "Spec §5.8 AK-03 – Feature F-09 noch nicht gebaut"]
async fn ak03_mobilizon_instanz_folgt_relay_und_listet_termin() {
    let app = common::app().await;
    let response = app
        .request(
            Request::get("/relay")
                .header(header::ACCEPT, ACTIVITY_JSON)
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    let relay = common::body_json(response).await;
    assert_eq!(relay["type"], "Application");

    todo!(
        "Fake-Mobilizon-Instanz: signiertes Follow an /relay/inbox, Accept \
         empfangen, danach Announce{{Event}} bei neuem öffentlichen Termin (§5.5)"
    );
}

/// AK-04: Ein Mobilizon-Nutzer folgt einem Verein und sieht dessen Termine.
///
/// Spec: §5.8 AK-04, §5.4 Termin (FEP-8a8e, Mobilizon-Felder), §5.5 Follow
#[tokio::test]
#[ignore = "Spec §5.8 AK-04 – Features F-01 und F-02 noch nicht gebaut"]
async fn ak04_mobilizon_nutzer_folgt_verein_und_sieht_termine() {
    let app = common::app().await;
    let id = app
        .insert_verein("tv-musterdorf", "TV Musterdorf 1890 e.V.", "active")
        .await;
    let uuid = "6f1d2c3e-0000-4000-8000-000000000001";
    app.insert_termin(id, uuid, "Kinderturnen", "2027-01-15T16:00:00Z")
        .await;

    // Termin als Event mit Mobilizon-Feldern abrufbar.
    let response = app
        .request(
            Request::get(format!("/e/{uuid}"))
                .header(header::ACCEPT, ACTIVITY_JSON)
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    let event = common::body_json(response).await;
    assert_eq!(event["type"], "Event");
    assert_eq!(event["joinMode"], "external");
    assert_eq!(event["location"]["type"], "Place");
    assert!(
        event.get("attachment").is_none(),
        "keine Image-Anhänge (§5.4)"
    );

    todo!("Fake-Mobilizon-Nutzer: Follow, dann Create{{Event}} in dessen Inbox (§5.5, §5.6)");
}

/// AK-05: Eine Antwort aus Mastodon landet im Posteingang des Vereins.
///
/// Spec: §5.8 AK-05, §5.5 Create{Note}, §5.3 `inbox_item`
#[tokio::test]
#[ignore = "Spec §5.8 AK-05 – Feature F-06 noch nicht gebaut"]
async fn ak05_antwort_aus_mastodon_landet_im_posteingang() {
    todo!(
        "Signiertes Create{{Note}} mit inReplyTo auf einen eigenen Termin an \
         /inbox senden → 202; danach Eintrag in inbox_item (§5.5)"
    );
}

/// AK-06: Ändern und Löschen eines Termins kommt bei Mastodon und Mobilizon an.
///
/// Spec: §5.8 AK-06, §5.6 Zustellung (Update{Event}, Delete mit Tombstone)
#[tokio::test]
#[ignore = "Spec §5.8 AK-06 – Feature F-02 und Zustellung noch nicht gebaut"]
async fn ak06_aendern_und_loeschen_eines_termins_wird_zugestellt() {
    todo!(
        "Fake-Inboxen (Mastodon, Mobilizon) als Follower; Termin ändern → \
         Update{{Event}}, löschen → Delete mit Tombstone (§5.6)"
    );
}

/// AK-07: Die Karte zeigt alle aktiven Vereine und kommenden Termine,
/// filterbar nach Kategorie und Datum.
///
/// Spec: §5.8 AK-07, §5.2 `/karte.geojson`, §4 F-04
#[tokio::test]
#[ignore = "Spec §5.8 AK-07 – Feature F-04 noch nicht gebaut"]
async fn ak07_karte_zeigt_aktive_vereine_und_kommende_termine_filterbar() {
    let app = common::app().await;
    let aktiv = app
        .insert_verein("tv-musterdorf", "TV Musterdorf", "active")
        .await;
    app.insert_verein("wartet", "Noch nicht freigeschaltet", "pending")
        .await;
    app.insert_termin(aktiv, "uuid-zukunft", "Kommend", "2099-01-01T10:00:00Z")
        .await;
    app.insert_termin(aktiv, "uuid-vergangen", "Vorbei", "2000-01-01T10:00:00Z")
        .await;

    let response = app.get("/karte.geojson").await;
    assert_eq!(response.status(), StatusCode::OK);
    let geojson = common::body_json(response).await;
    assert_eq!(geojson["type"], "FeatureCollection");
    let text = geojson.to_string();
    assert!(text.contains("TV Musterdorf"));
    assert!(text.contains("Kommend"));
    assert!(!text.contains("Noch nicht freigeschaltet"));
    assert!(!text.contains("Vorbei"));

    todo!("Filter nach Kategorie und Datum – Parameter erst in Spec §5.2 festlegen (§0.3 Q-04)");
}

/// AK-08: Der iCal-Feed lässt sich in einen Kalender einbinden.
///
/// Spec: §5.8 AK-08, §5.2 Feeds, §4 F-05
#[tokio::test]
#[ignore = "Spec §5.8 AK-08 – Feature F-05 noch nicht gebaut"]
async fn ak08_ical_feed_laesst_sich_einbinden() {
    let app = common::app().await;
    let id = app
        .insert_verein("tv-musterdorf", "TV Musterdorf", "active")
        .await;
    app.insert_termin(id, "uuid-1", "Kinderturnen", "2099-01-15T16:00:00Z")
        .await;

    for uri in ["/termine.ics", "/v/tv-musterdorf.ics"] {
        let response = app.get(uri).await;
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
        assert!(response.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/calendar"));
        let ics = common::body_string(response).await;
        // RFC 5545: CRLF-Zeilenenden, Pflichtfelder
        assert!(ics.starts_with("BEGIN:VCALENDAR\r\n"), "{uri}");
        assert!(ics.contains("VERSION:2.0\r\n"));
        assert!(ics.contains("PRODID:"));
        assert!(ics.contains("BEGIN:VEVENT\r\n"));
        assert!(ics.contains("UID:"));
        assert!(ics.contains("DTSTAMP:"));
        assert!(ics.contains("SUMMARY:Kinderturnen\r\n"));
        assert!(ics.trim_end().ends_with("END:VCALENDAR"));
    }
}

/// AK-09: Unsignierte oder falsch signierte Anfragen an die Inbox werden mit
/// 401 abgelehnt.
///
/// Spec: §5.8 AK-09, §5.5 Eingang (HTTP Signatures, draft-cavage [Konv])
#[tokio::test]
#[ignore = "Spec §5.8 AK-09 – Inbox (F-01) noch nicht gebaut"]
async fn ak09_unsignierte_oder_falsch_signierte_inbox_anfragen_ergeben_401() {
    let app = common::app().await;
    app.insert_verein("tv-musterdorf", "TV Musterdorf", "active")
        .await;
    let follow = serde_json::json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": "https://mastodon.example/follows/1",
        "type": "Follow",
        "actor": "https://mastodon.example/users/alice",
        "object": "https://vereine.example/v/tv-musterdorf"
    })
    .to_string();

    // Unsigniert, an Vereins-Inbox und Shared Inbox
    for uri in ["/v/tv-musterdorf/inbox", "/inbox", "/relay/inbox"] {
        let response = app
            .request(
                Request::post(uri)
                    .header(header::CONTENT_TYPE, ACTIVITY_JSON)
                    .body(Body::from(follow.clone()))
                    .unwrap(),
            )
            .await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{uri}");
    }

    // Falsch signiert: Signature-Header mit ungültiger Signatur
    let response = app
        .request(
            Request::post("/inbox")
                .header(header::CONTENT_TYPE, ACTIVITY_JSON)
                .header(header::DATE, "Sat, 12 Dec 2026 12:00:00 GMT")
                .header(
                    "signature",
                    r#"keyId="https://mastodon.example/users/alice#main-key",algorithm="rsa-sha256",headers="(request-target) host date digest",signature="AAAA""#,
                )
                .body(Body::from(follow))
                .unwrap(),
        )
        .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

/// AK-10: Installation auf einem frischen Server mit Binary,
/// Konfigurationsdatei und Caddy in unter 15 Minuten.
///
/// Wird manuell geprüft (Installationsanleitung im README, Stoppuhr). Der Test
/// hält das Kriterium sichtbar und prüft die automatisierbaren Voraussetzungen.
///
/// Spec: §5.8 AK-10, §5.7 Betrieb
#[tokio::test]
#[ignore = "Spec §5.8 AK-10 – manuelle Prüfung; Installationsanleitung fehlt noch"]
async fn ak10_installation_in_unter_15_minuten() {
    let readme = include_str!("../README.md");
    assert!(
        readme.contains("Caddyfile"),
        "README enthält eine Installationsanleitung mit Caddy"
    );
    todo!("Manuelle Abnahme auf frischem Server protokollieren (docs/)");
}
