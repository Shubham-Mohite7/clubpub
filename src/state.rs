//! Gemeinsamer Anwendungszustand, über `activitypub_federation::config::Data`
//! in jedem Handler verfügbar.

use crate::config::Config;
use sqlx::SqlitePool;
use std::sync::Arc;

/// Anwendungszustand (günstig zu klonen).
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
