//! askama templates (compiled at build time, located in `templates/`).
//!
//! Spec: §2.2 Frontend

use askama::Template;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};

/// Home page with map and list.
///
/// Spec: §4 F-04 Map and list, §5.2 (`GET /`)
#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate<'a> {
    pub domain: &'a str,
}

/// Renders a template as an HTML response.
pub fn render(template: &impl Template) -> Response {
    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(err) => {
            tracing::error!(%err, "template error");
            (StatusCode::INTERNAL_SERVER_ERROR, "internal error").into_response()
        }
    }
}
