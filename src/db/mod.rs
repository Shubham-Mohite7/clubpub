//! Database access: SQLite via sqlx, migrations embedded.
//!
//! Spec: §5.3 Data model, ADR 0005

pub mod actors;
pub mod models;
pub mod startup;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::SqlitePool;
use std::path::Path;
use std::time::Duration;

/// Opens (and creates if needed) the SQLite database in WAL mode.
///
/// Spec: §2.2 (SQLite in WAL mode), §5.7 (one SQLite file)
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

/// Runs all migrations from `migrations/` (embedded into the binary).
///
/// Spec: §5.3 Data model
pub async fn migrate(pool: &SqlitePool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

/// Checks that the database responds (for `GET /healthz`).
///
/// Spec: §5.2 URL scheme (`/healthz`)
pub async fn ping(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1").execute(pool).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrations_create_first_schema() {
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

    /// Spec: §5.3 revision 2 – migration 2 rebuilds `actor` (new status
    /// values and columns, nullable `private_key_pem`, index
    /// `actor(kind, status, category)`) without losing rows, and adds
    /// `instance.default_timezone`.
    #[tokio::test]
    async fn migration2_actor_revision2_keeps_rows() {
        let dir = tempfile::tempdir().unwrap();
        let pool = connect(&dir.path().join("test.sqlite")).await.unwrap();
        let migrator = sqlx::migrate!("./migrations");
        // One single connection throughout, so the table rebuild is visible
        // to every following statement (no pooled-connection snapshot race).
        let mut conn = pool.acquire().await.unwrap();

        // Apply only migration 1, then insert rows into the old schema.
        migrator.run_to(20261212000000, &mut *conn).await.unwrap();
        sqlx::query(
            "INSERT INTO actor (kind, slug, ap_id, name, status, private_key_pem, public_key_pem)
             VALUES ('group', 'tv-musterdorf', 'https://vereine.example/v/tv-musterdorf', 'TV Musterdorf', 'active', 'PRIVATE', 'PUBLIC')",
        )
        .execute(&mut *conn)
        .await
        .unwrap();
        let (actor_id,): (i64,) =
            sqlx::query_as("SELECT id FROM actor WHERE slug = 'tv-musterdorf'")
                .fetch_one(&mut *conn)
                .await
                .unwrap();
        sqlx::query(
            "INSERT INTO follower (local_actor_id, remote_actor_id, follow_activity_id)
             VALUES (?, 'https://mastodon.example/users/alice', 'https://mastodon.example/follows/1')",
        )
        .bind(actor_id)
        .execute(&mut *conn)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO event (uuid, actor_id, name, start_time) VALUES ('uuid-1', ?, 'Kinderturnen', '2027-01-15T16:00:00Z')",
        )
        .bind(actor_id)
        .execute(&mut *conn)
        .await
        .unwrap();

        // Apply migration 2.
        migrator.run(&mut *conn).await.unwrap();

        // Rows survived the table rebuild; new columns have their defaults.
        let actor = sqlx::query_as::<_, crate::db::models::Actor>(
            "SELECT * FROM actor WHERE slug = 'tv-musterdorf'",
        )
        .fetch_one(&mut *conn)
        .await
        .unwrap();
        assert_eq!(actor.status, "active");
        assert_eq!(actor.private_key_pem.as_deref(), Some("PRIVATE"));
        assert!(actor.discoverable);
        assert_eq!(actor.legal_form, None);
        assert_eq!(actor.status_reason, None);
        let (followers,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM follower")
            .fetch_one(&mut *conn)
            .await
            .unwrap();
        assert_eq!(followers, 1);
        let (events,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM event")
            .fetch_one(&mut *conn)
            .await
            .unwrap();
        assert_eq!(events, 1);

        // Status CHECK now allows rejected/deleted; private_key_pem is nullable.
        let (sql,): (String,) =
            sqlx::query_as("SELECT sql FROM sqlite_master WHERE name = 'actor'")
                .fetch_one(&mut *conn)
                .await
                .unwrap();
        assert!(sql.contains("'rejected'"), "{sql}");
        assert!(sql.contains("'deleted'"), "{sql}");
        let (notnull,): (i64,) = sqlx::query_as(
            "SELECT [notnull] FROM pragma_table_info('actor') WHERE name = 'private_key_pem'",
        )
        .fetch_one(&mut *conn)
        .await
        .unwrap();
        assert_eq!(notnull, 0, "private_key_pem must be nullable");

        // Index per §5.3 and instance.default_timezone.
        let (idx,): (String,) = sqlx::query_as(
            "SELECT sql FROM sqlite_master WHERE name = 'actor_kind_status_category_idx'",
        )
        .fetch_one(&mut *conn)
        .await
        .unwrap();
        assert!(idx.contains("kind, status, category"), "{idx}");
        let (col, default): (String, Option<String>) = sqlx::query_as(
            "SELECT name, dflt_value FROM pragma_table_info('instance') WHERE name = 'default_timezone'",
        )
        .fetch_one(&mut *conn)
        .await
        .unwrap();
        assert_eq!(col, "default_timezone");
        assert_eq!(default.as_deref(), Some("'Europe/Berlin'"));

        // Foreign keys still work after the rebuild.
        let fk: Vec<(i64,)> = sqlx::query_as("PRAGMA foreign_key_check")
            .fetch_all(&mut *conn)
            .await
            .unwrap();
        assert!(fk.is_empty(), "foreign key violations: {fk:?}");
    }
}
