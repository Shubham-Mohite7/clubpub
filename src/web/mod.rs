//! Backend routes that are not federation protocol: health check, feeds.
//!
//! The backend is headless (ADR 0009): it serves AS2, feeds and the API, no
//! HTML. All web UI paths belong to the separate UI deployment (§5.7.4).

pub mod routes;
