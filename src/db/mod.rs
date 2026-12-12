//! Datenbankzugriff: SQLite über sqlx, Migrationen eingebettet.
//!
//! Spec: §5.3 Datenmodell, ADR 0005

pub mod models;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::SqlitePool;
use std::path::Path;
use std::time::Duration;

/// Öffnet (und erzeugt bei Bedarf) die SQLite-Datenbank im WAL-Modus.
///
/// Spec: §2.2 (SQLite im WAL-Modus), §5.7 (eine SQLite-Datei)
pub async fn connect(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir)?;
        }
    }
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));
    SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await
}

/// Führt alle Migrationen aus `migrations/` aus (in die Binary eingebettet).
///
/// Spec: §5.3 Datenmodell
pub async fn migrate(pool: &SqlitePool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

/// Prüft, ob die Datenbank antwortet (für `GET /healthz`).
///
/// Spec: §5.2 URL-Schema (`/healthz`)
pub async fn ping(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1").execute(pool).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrationen_legen_erstes_schema_an() {
        let dir = tempfile::tempdir().unwrap();
        let pool = connect(&dir.path().join("test.sqlite")).await.unwrap();
        migrate(&pool).await.unwrap();

        let tables: Vec<(String,)> = sqlx::query_as(
            "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE '\\_%' ESCAPE '\\' AND name NOT LIKE 'sqlite%' ORDER BY name",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        let tables: Vec<_> = tables.into_iter().map(|(n,)| n).collect();
        assert_eq!(
            tables,
            ["actor", "delivery_job", "event", "follower", "instance"]
        );

        let (mode,): (String,) = sqlx::query_as("PRAGMA journal_mode")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(mode, "wal");
    }
}
