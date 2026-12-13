//! Configuration from a TOML file.
//!
//! Spec: §5.7 Operations

use serde::Deserialize;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

/// File name of the SQLite database in the data directory.
pub const DATABASE_FILE: &str = "clubpub.sqlite";
/// File name of the tile file in the data directory (ADR 0006).
pub const TILES_FILE: &str = "saarland.pmtiles";

/// Instance configuration.
///
/// Spec: §5.7 Operations
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Public host name without scheme and port, e.g. `vereine.example`.
    pub domain: String,
    /// Address the HTTP server listens on.
    pub listen: SocketAddr,
    /// Data directory holding the SQLite file and the tile file.
    pub data_dir: PathBuf,
    /// Email address of the instance admin.
    pub admin_email: String,
    /// Development mode: allows federation over `http` and with `localhost`.
    #[serde(default)]
    pub debug: bool,
    /// Optional SMTP access.
    #[serde(default)]
    pub smtp: Option<SmtpConfig>,
}

/// SMTP access for outgoing email.
///
/// Spec: §5.7 Operations (optional)
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub from: String,
}

impl Config {
    /// Reads and validates the configuration from a file.
    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Self::parse(&text)
    }

    /// Parses and validates the configuration from TOML text.
    pub fn parse(text: &str) -> anyhow::Result<Self> {
        let config: Config = toml::from_str(text)?;
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> anyhow::Result<()> {
        let valid_domain = !self.domain.is_empty()
            && self
                .domain
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
        anyhow::ensure!(
            valid_domain,
            "domain must be a plain host name without scheme and port: {:?}",
            self.domain
        );
        Ok(())
    }

    /// Path of the SQLite database.
    pub fn database_path(&self) -> PathBuf {
        self.data_dir.join(DATABASE_FILE)
    }

    /// Path of the PMTiles file.
    pub fn tiles_path(&self) -> PathBuf {
        self.data_dir.join(TILES_FILE)
    }

    /// Base URL of the instance (`https://domain`, `http://domain` in debug mode).
    pub fn base_url(&self) -> String {
        let scheme = if self.debug { "http" } else { "https" };
        format!("{scheme}://{}", self.domain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_config_is_valid() {
        let config = Config::parse(include_str!("../config.example.toml")).unwrap();
        assert_eq!(config.domain, "vereine.example");
        assert!(!config.debug);
        assert!(config.smtp.is_none());
        assert_eq!(
            config.database_path(),
            PathBuf::from("./data/clubpub.sqlite")
        );
    }

    #[test]
    fn domain_with_scheme_or_port_is_rejected() {
        for domain in ["https://vereine.example", "vereine.example:8080", ""] {
            let text = format!(
                "domain = {domain:?}\nlisten = \"127.0.0.1:8080\"\ndata_dir = \"d\"\nadmin_email = \"a@b\"\n"
            );
            assert!(Config::parse(&text).is_err(), "{domain} should be invalid");
        }
    }
}
