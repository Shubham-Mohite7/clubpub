//! Startup steps after opening the database: domain guard, pre-migration
//! backup, migrations, instance row sync.
//!
//! Spec: §5.7.1 Startup order, §5.3 Instance row, §5.7.5 Upgrade

use crate::config::Config;
use sqlx::SqlitePool;
use std::path::PathBuf;

/// Name of the directory for pre-migration backups, relative to `data_dir`.
///
/// Spec: §5.7.5
pub const BACKUPS_DIR: &str = "backups";

/// Runs the startup steps of spec §5.7.1 in order: check `domain` against
/// the instance row, write the pre-migration backup if migrations are
/// pending, run migrations, sync the instance row from `[instance]`.
///
/// Spec: §5.7.1 Startup order, §5.3 Instance row, §5.7.5
pub async fn run(pool: &SqlitePool, config: &Config) -> anyhow::Result<()> {
    domain_guard(pool, config).await?;
    migrate_with_backup(pool, config).await?;
    sync_instance_row(pool, config).await?;
    Ok(())
}

/// Refuses to start when the stored instance `domain` differs from the
/// configuration: every actor id contains the domain, a change would
/// orphan all followers. The database is left unchanged.
///
/// Spec: §5.3 Instance row, §5.7.1
pub async fn domain_guard(pool: &SqlitePool, config: &Config) -> anyhow::Result<()> {
    let table_exists: Option<(String,)> =
        sqlx::query_as("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'instance'")
            .fetch_optional(pool)
            .await?;
    if table_exists.is_none() {
        return Ok(()); // fresh database, no instance row yet
    }
    let stored: Option<(String,)> = sqlx::query_as("SELECT domain FROM instance WHERE id = 1")
        .fetch_optional(pool)
        .await?;
    if let Some((stored,)) = stored {
        anyhow::ensure!(
            stored == config.domain,
            "domain changed: the database (instance row) has domain {stored:?}, the \
             configuration has {:?}; every actor id contains the domain, changing it \
             would orphan all followers (§5.3)",
            config.domain
        );
    }
    Ok(())
}

/// Writes the pre-migration backup if migrations are pending and the
/// database already has applied migrations (a fresh database gets none),
/// then runs all pending migrations.
///
/// Spec: §5.7.5 Upgrade, §5.7.1
pub async fn migrate_with_backup(pool: &SqlitePool, config: &Config) -> anyhow::Result<()> {
    let migrator = sqlx::migrate!("./migrations");
    let applied = applied_migrations(pool).await?;
    let pending = migrator
        .migrations
        .iter()
        .any(|m| !applied.contains(&m.version));
    if pending {
        if let Some(&last) = applied.iter().max() {
            pre_migration_backup(pool, config, last).await?;
        }
    }
    crate::db::migrate(pool).await?;
    Ok(())
}

/// Versions of the applied migrations; empty on a fresh database (the
/// `_sqlx_migrations` table does not exist yet).
async fn applied_migrations(pool: &SqlitePool) -> anyhow::Result<Vec<i64>> {
    let table_exists: Option<(String,)> = sqlx::query_as(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name = '_sqlx_migrations'",
    )
    .fetch_optional(pool)
    .await?;
    if table_exists.is_none() {
        return Ok(Vec::new());
    }
    Ok(sqlx::query_scalar("SELECT version FROM _sqlx_migrations")
        .fetch_all(pool)
        .await?)
}

/// Writes `{data_dir}/backups/pre-migrate-{last_migration}-{timestamp}.sqlite`
/// with `VACUUM INTO` (`{timestamp}` = `YYYYMMDD-HHMMSS` UTC) and file mode
/// `0600` on Unix; creates `backups/` if missing. Backups contain private
/// keys, so they are secret (§5.7.5).
///
/// Spec: §5.7.5 Upgrade
async fn pre_migration_backup(
    pool: &SqlitePool,
    config: &Config,
    last_migration: i64,
) -> anyhow::Result<PathBuf> {
    let backups_dir = config.data_dir.join(BACKUPS_DIR);
    std::fs::create_dir_all(&backups_dir)?;
    // The directory is private, so the backup is never readable by others,
    // not even between `VACUUM INTO` and the `chmod` below (§5.7.5).
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&backups_dir, std::fs::Permissions::from_mode(0o700))?;
    }
    let timestamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let file = backups_dir.join(format!("pre-migrate-{last_migration}-{timestamp}.sqlite"));
    // Escape single quotes for the SQL string literal; the path comes from our
    // own configuration (`data_dir`), not from user input, so the statement is
    // safe (VACUUM INTO takes no bind parameters).
    let literal = file.to_string_lossy().replace('\'', "''");
    let sql = format!("VACUUM INTO '{literal}'");
    sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
        .execute(pool)
        .await?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600))?;
    }
    tracing::info!(path = %file.display(), last_migration, "pre-migration backup written");
    Ok(file)
}

/// Creates the instance row on first start (`id = 1`, `domain`,
/// `created_at`) and writes `name`, `description` and `default_timezone`
/// from `[instance]` on every start. The configuration is the only source of
/// instance settings.
///
/// Spec: §5.3 Instance row, §5.7.2
pub async fn sync_instance_row(pool: &SqlitePool, config: &Config) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO instance (id, domain, name, description, default_timezone)
         VALUES (1, ?, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            description = excluded.description,
            default_timezone = excluded.default_timezone",
    )
    .bind(&config.domain)
    .bind(&config.instance.name)
    .bind(&config.instance.description)
    .bind(&config.instance.timezone)
    .execute(pool)
    .await?;
    Ok(())
}
