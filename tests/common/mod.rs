//! Gemeinsame Hilfsfunktionen für Integrationstests.
#![allow(dead_code)]

use axum::body::Body;
use axum::http::{Request, Response};
use axum::Router;
use clubpub::{AppState, Config};
use http_body_util::BodyExt;
use tempfile::TempDir;
use tower::ServiceExt;

pub const DOMAIN: &str = "vereine.example";

/// Testinstanz mit eigener SQLite-Datei in einem temporären Verzeichnis.
pub struct TestApp {
    pub router: Router,
    pub state: AppState,
    _dir: TempDir,
}

pub async fn app() -> TestApp {
    let dir = tempfile::tempdir().expect("tempdir");
    let config = Config {
        domain: DOMAIN.to_owned(),
        listen: "127.0.0.1:0".parse().unwrap(),
        data_dir: dir.path().to_owned(),
        admin_email: "admin@vereine.example".to_owned(),
        debug: false,
        smtp: None,
    };
    let app = clubpub::build(config).await.expect("App bauen");
    let state = app.federation.to_request_data().app_data().clone();
    TestApp {
        router: app.router,
        state,
        _dir: dir,
    }
}

impl TestApp {
    pub async fn request(&self, request: Request<Body>) -> Response<Body> {
        self.router.clone().oneshot(request).await.expect("Anfrage")
    }

    pub async fn get(&self, uri: &str) -> Response<Body> {
        self.request(Request::get(uri).body(Body::empty()).unwrap())
            .await
    }

    /// Legt einen Verein direkt in der Datenbank an (Schlüssel sind Platzhalter).
    pub async fn insert_verein(&self, slug: &str, name: &str, status: &str) -> i64 {
        let ap_id = format!("https://{DOMAIN}/v/{slug}");
        sqlx::query_scalar(
            "INSERT INTO actor (kind, slug, ap_id, name, status, lat, lon, category, private_key_pem, public_key_pem)
             VALUES ('group', ?, ?, ?, ?, 49.23, 7.0, 'sport', 'PRIVATE', 'PUBLIC') RETURNING id",
        )
        .bind(slug)
        .bind(ap_id)
        .bind(name)
        .bind(status)
        .fetch_one(&self.state.db)
        .await
        .expect("Verein anlegen")
    }

    /// Legt einen Termin direkt in der Datenbank an.
    pub async fn insert_termin(&self, actor_id: i64, uuid: &str, name: &str, start: &str) {
        sqlx::query(
            "INSERT INTO event (uuid, actor_id, name, start_time, location_name, locality, lat, lon)
             VALUES (?, ?, ?, ?, 'Turnhalle Musterdorf', 'Musterdorf', 49.23, 7.0)",
        )
        .bind(uuid)
        .bind(actor_id)
        .bind(name)
        .bind(start)
        .execute(&self.state.db)
        .await
        .expect("Termin anlegen");
    }
}

pub async fn body_string(response: Response<Body>) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

pub async fn body_json(response: Response<Body>) -> serde_json::Value {
    serde_json::from_str(&body_string(response).await).expect("JSON")
}
