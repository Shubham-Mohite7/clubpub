//! Web interface: routes, server-side templates (askama), static files.
//!
//! No SPA; little JavaScript, only for the map (spec §2.2). User-facing text
//! is German (ADR 0008).

pub mod assets;
pub mod routes;
pub mod templates;
