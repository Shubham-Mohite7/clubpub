//! Application error type and mapping to HTTP status codes.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// Result type of the application.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Application error.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Defined by the spec but not built yet.
    /// Holds the spec section, e.g. `"§5.5 Incoming activities"`.
    #[error("not implemented yet (spec {0})")]
    NotImplemented(&'static str),
    #[error("not found")]
    NotFound,
    #[error("bad request: {0}")]
    BadRequest(String),
    /// Missing or invalid HTTP signature (spec §5.5, AC-09) [Conv].
    #[error("unauthorized")]
    Unauthorized,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Federation(#[from] activitypub_federation::error::Error),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl Error {
    /// HTTP status for this error.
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
            tracing::error!(error = %self, "internal error");
            return (status, "internal error").into_response();
        }
        (status, self.to_string()).into_response()
    }
}
