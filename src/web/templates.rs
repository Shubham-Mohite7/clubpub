//! askama-Templates (zur Kompilierzeit übersetzt, liegen in `templates/`).
//!
//! Spec: §2.2 Frontend

use askama::Template;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};

/// Startseite mit Karte und Liste.
///
/// Spec: §4 F-04 Karte und Liste, §5.2 (`GET /`)
#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate<'a> {
    pub domain: &'a str,
}

/// Rendert ein Template als HTML-Antwort.
pub fn render(template: &impl Template) -> Response {
    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(err) => {
            tracing::error!(%err, "Template-Fehler");
            (StatusCode::INTERNAL_SERVER_ERROR, "Interner Fehler").into_response()
        }
    }
}
