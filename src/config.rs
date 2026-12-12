//! Konfiguration aus einer TOML-Datei.
//!
//! Spec: §5.7 Betrieb

use serde::Deserialize;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

/// Dateiname der SQLite-Datenbank im Datenverzeichnis.
pub const DATABASE_FILE: &str = "clubpub.sqlite";
/// Dateiname der Kachel-Datei im Datenverzeichnis (ADR 0006).
pub const TILES_FILE: &str = "saarland.pmtiles";

/// Instanzkonfiguration.
///
/// Spec: §5.7 Betrieb
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Öffentlicher Hostname ohne Schema und Port, z. B. `vereine.example`.
    pub domain: String,
    /// Adresse, auf der der HTTP-Server lauscht.
    pub listen: SocketAddr,
    /// Datenverzeichnis mit SQLite-Datei und Kachel-Datei.
    pub data_dir: PathBuf,
    /// E-Mail-Adresse des Instanz-Admins.
    pub admin_email: String,
    /// Entwicklungsmodus: erlaubt Föderation über `http` und mit `localhost`.
    #[serde(default)]
    pub debug: bool,
    /// Optionaler SMTP-Zugang.
    #[serde(default)]
    pub smtp: Option<SmtpConfig>,
}

/// SMTP-Zugang für ausgehende E-Mails.
///
/// Spec: §5.7 Betrieb (optional)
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
    /// Liest und prüft die Konfiguration aus einer Datei.
    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Self::parse(&text)
    }

    /// Parst und prüft die Konfiguration aus TOML-Text.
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
            "domain muss ein reiner Hostname ohne Schema und Port sein: {:?}",
            self.domain
        );
        Ok(())
    }

    /// Pfad der SQLite-Datenbank.
    pub fn database_path(&self) -> PathBuf {
        self.data_dir.join(DATABASE_FILE)
    }

    /// Pfad der PMTiles-Datei.
    pub fn tiles_path(&self) -> PathBuf {
        self.data_dir.join(TILES_FILE)
    }

    /// Basis-URL der Instanz (`https://domain`, im Debug-Modus `http://domain`).
    pub fn base_url(&self) -> String {
        let scheme = if self.debug { "http" } else { "https" };
        format!("{scheme}://{}", self.domain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beispielkonfiguration_ist_gueltig() {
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
    fn domain_mit_schema_oder_port_wird_abgelehnt() {
        for domain in ["https://vereine.example", "vereine.example:8080", ""] {
            let text = format!(
                "domain = {domain:?}\nlisten = \"127.0.0.1:8080\"\ndata_dir = \"d\"\nadmin_email = \"a@b\"\n"
            );
            assert!(
                Config::parse(&text).is_err(),
                "{domain} sollte ungültig sein"
            );
        }
    }
}
