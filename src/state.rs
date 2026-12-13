//! Shared application state, available in every handler via
//! `activitypub_federation::config::Data`.

use crate::config::Config;
use sqlx::SqlitePool;
use std::sync::Arc;

/// Application state (cheap to clone).
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: SqlitePool,
}

impl AppState {
    pub fn new(config: Config, db: SqlitePool) -> Self {
        Self {
            config: Arc::new(config),
            db,
        }
    }
}
