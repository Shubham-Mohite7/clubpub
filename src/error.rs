//! Fehlertyp der Anwendung und Abbildung auf HTTP-Statuscodes.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// Ergebnis-Typ der Anwendung.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Anwendungsfehler.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Funktion ist laut Spec vorgesehen, aber noch nicht gebaut.
    /// Enthält den Spec-Abschnitt, z. B. `"§5.5 Eingehende Activities"`.
    #[error("noch nicht implementiert (Spec {0})")]
    NotImplemented(&'static str),
    #[error("nicht gefunden")]
    NotFound,
    #[error("ungültige Anfrage: {0}")]
    BadRequest(String),
    /// Fehlende oder ungültige HTTP-Signatur (Spec §5.5, AK-09) [Konv].
    #[error("nicht autorisiert")]
    Unauthorized,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Federation(#[from] activitypub_federation::error::Error),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl Error {
    /// HTTP-Status für diesen Fehler.
    pub fn status(&self) -> StatusCode {
        match self {
            Error::NotImplemented(_) => StatusCode::NOT_IMPLEMENTED,
            Error::NotFound => StatusCode::NOT_FOUND,
            Error::BadRequest(_) => StatusCode::BAD_REQUEST,
            Error::Unauthorized => StatusCode::UNAUTHORIZED,
            Error::Database(_) | Error::Federation(_) | Error::Internal(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let status = self.status();
        if status.is_server_error() && status != StatusCode::NOT_IMPLEMENTED {
            tracing::error!(error = %self, "Interner Fehler");
            return (status, "Interner Fehler").into_response();
        }
        (status, self.to_string()).into_response()
    }
}
