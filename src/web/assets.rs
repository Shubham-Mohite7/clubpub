//! Eingebettete statische Dateien und die externe Kachel-Datei.
//!
//! Spec: §2.2 (Karte, Auslieferung), §5.2 (`/static`, `/tiles`), ADR 0006

use crate::error::{Error, Result};
use crate::federation::FedData;
use axum::body::Body;
use axum::extract::Path;
use axum::http::{header, Request};
use axum::response::{IntoResponse, Response};
use rust_embed::RustEmbed;
use tower::ServiceExt;
use tower_http::services::ServeFile;

/// Inhalt von `static/`, zur Kompilierzeit eingebettet.
#[derive(RustEmbed)]
#[folder = "static/"]
#[exclude = "tiles/*"]
pub struct Static;

/// `GET /static/{pfad}` – eingebettete Datei ausliefern.
///
/// Spec: §5.2 URL-Schema (`/static/…`)
pub async fn static_file(Path(path): Path<String>) -> Result<Response> {
    let file = Static::get(&path).ok_or(Error::NotFound)?;
    let mime = mime_guess::from_path(&path).first_or_octet_stream();
    Ok((
        [
            (header::CONTENT_TYPE, mime.as_ref().to_owned()),
            (header::CACHE_CONTROL, "public, max-age=3600".to_owned()),
        ],
        file.data.into_owned(),
    )
        .into_response())
}

/// `GET /tiles/saarland.pmtiles` – Kachel-Datei aus dem Datenverzeichnis mit
/// HTTP-Range-Unterstützung (PMTiles liest per Range-Anfragen).
///
/// Spec: §5.2 URL-Schema (`/tiles/saarland.pmtiles`), ADR 0006
pub async fn tiles(data: FedData, request: Request<Body>) -> Result<Response> {
    let path = data.config.tiles_path();
    if !path.is_file() {
        return Err(Error::NotFound);
    }
    let response = ServeFile::new(path)
        .oneshot(request)
        .await
        .map_err(|err| Error::Internal(err.into()))?;
    Ok(response.into_response())
}
