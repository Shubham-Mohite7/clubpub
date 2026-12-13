//! Configuration from a TOML file.
//!
//! Spec: §5.7 Operations, §5.7.2 Configuration

use serde::Deserialize;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

/// File name of the SQLite database in the data directory.
pub const DATABASE_FILE: &str = "clubpub.sqlite";
/// File name of the tile file in the data directory (moved to the web UI
/// deployment with ADR 0009; removed from the backend in the same step).
pub const TILES_FILE: &str = "saarland.pmtiles";

/// Instance configuration.
///
/// Spec: §5.7.2 Configuration
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Public host name without scheme and port, e.g. `vereine.example`.
    pub domain: String,
    /// Address the HTTP server listens on.
    pub listen: SocketAddr,
    /// Data directory holding the SQLite file.
    pub data_dir: PathBuf,
    /// Email address of the instance admin.
    pub admin_email: String,
    /// Development mode: allows federation over `http` and with `localhost`.
    #[serde(default)]
    pub debug: bool,
    /// Optional `[instance]` section (defaults per spec §5.7.2).
    #[serde(default)]
    pub instance: InstanceConfig,
    /// Optional `[web]` section: URLs of the web UI (ADR 0009).
    #[serde(default)]
    pub web: WebConfig,
    /// Optional SMTP access.
    #[serde(default)]
    pub smtp: Option<SmtpConfig>,
}

/// `[instance]` section: metadata of the instance.
///
/// Spec: §5.7.2 Configuration
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct InstanceConfig {
    /// Instance name (also the relay actor's `name`, §5.4.2).
    pub name: String,
    /// Region for `addressRegion` (§5.4.3).
    pub region: String,
    /// Country for `addressCountry` (§5.4.3).
    pub country: String,
    /// Default time zone of the instance.
    pub timezone: String,
    /// Whether registration is open (NodeInfo `openRegistrations`, §5.2).
    pub registration_open: bool,
}

impl Default for InstanceConfig {
    fn default() -> Self {
        Self {
            name: "Vereine im Saarland".to_owned(),
            region: "Saarland".to_owned(),
            country: "DE".to_owned(),
            timezone: "Europe/Berlin".to_owned(),
            registration_open: true,
        }
    }
}

/// `[web]` section: URLs of the web UI (ADR 0009). The paths are templates
/// with `{slug}`, `{uuid}` and `{token}`.
///
/// Spec: §5.7.2 Configuration
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct WebConfig {
    /// Base URL of the web UI; empty = derived from `domain`
    /// (`https://{domain}`, `http` in debug mode). Must have the same host
    /// as `domain` (§5.4: Mastodon drops `url` on a different host).
    pub base_url: String,
    /// Club page template.
    pub club: String,
    /// Event page template.
    pub event: String,
    /// Announcement page template.
    pub note: String,
    /// Email verification page template.
    pub verify_email: String,
    /// Password reset page template.
    pub reset_password: String,
}

impl Default for WebConfig {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            club: "/verein/{slug}".to_owned(),
            event: "/termin/{uuid}".to_owned(),
            note: "/mitteilung/{uuid}".to_owned(),
            verify_email: "/registrieren/bestaetigen?token={token}".to_owned(),
            reset_password: "/passwort-zuruecksetzen?token={token}".to_owned(),
        }
    }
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
        // §5.7.2: [web].base_url must have the same host as `domain`
        // (§5.4: Mastodon drops `url` on a different host).
        if !self.web.base_url.is_empty() {
            let url = url::Url::parse(&self.web.base_url)
                .map_err(|err| anyhow::anyhow!("[web].base_url is not a URL: {err}"))?;
            anyhow::ensure!(
                url.host_str() == Some(self.domain.as_str()),
                "[web].base_url host {:?} must equal domain {:?}",
                url.host_str(),
                self.domain
            );
        }
        Ok(())
    }

    /// Path of the SQLite database.
    pub fn database_path(&self) -> PathBuf {
        self.data_dir.join(DATABASE_FILE)
    }

    /// Path of the PMTiles file (until ADR 0009 moves it to the UI).
    pub fn tiles_path(&self) -> PathBuf {
        self.data_dir.join(TILES_FILE)
    }

    /// Base URL of the backend (`https://domain`, `http://domain` in debug
    /// mode); actor ids and WebFinger addresses are built from it.
    pub fn base_url(&self) -> String {
        let scheme = if self.debug { "http" } else { "https" };
        format!("{scheme}://{}", self.domain)
    }

    /// Effective `[web]` base URL of the web UI: the configured
    /// `[web].base_url`, or `https://{domain}` (`http` in debug mode).
    ///
    /// Spec: §5.7.2 Configuration, ADR 0009
    pub fn web_base_url(&self) -> String {
        if self.web.base_url.is_empty() {
            self.base_url()
        } else {
            self.web.base_url.clone()
        }
    }

    /// Web UI URL of a club: `[web].base_url` + `club` template with
    /// `{slug}` filled in.
    ///
    /// Spec: §5.7.2 Configuration (`[web]`), §5.4 (`url`), §5.2 (303)
    pub fn web_club_url(&self, slug: &str) -> String {
        self.web_url(&self.web.club, "slug", slug)
    }

    /// Web UI URL of an event (`event` template with `{uuid}`).
    ///
    /// Spec: §5.7.2 Configuration (`[web]`), §5.4 (`url`)
    pub fn web_event_url(&self, uuid: &str) -> String {
        self.web_url(&self.web.event, "uuid", uuid)
    }

    /// Web UI URL of an announcement (`note` template with `{uuid}`).
    ///
    /// Spec: §5.7.2 Configuration (`[web]`), §5.4 (`url`)
    pub fn web_note_url(&self, uuid: &str) -> String {
        self.web_url(&self.web.note, "uuid", uuid)
    }

    /// Web UI URL of the email verification page (`verify_email` template
    /// with `{token}`).
    ///
    /// Spec: §5.7.2 Configuration (`[web]`), §5.11.1
    pub fn web_verify_email_url(&self, token: &str) -> String {
        self.web_url(&self.web.verify_email, "token", token)
    }

    /// Web UI URL of the password reset page (`reset_password` template with
    /// `{token}`).
    ///
    /// Spec: §5.7.2 Configuration (`[web]`), §5.11.1
    pub fn web_reset_password_url(&self, token: &str) -> String {
        self.web_url(&self.web.reset_password, "token", token)
    }

    /// Fills `{key}` in a `[web]` path template and prepends the web UI base
    /// URL.
    fn web_url(&self, template: &str, key: &str, value: &str) -> String {
        format!(
            "{}{}",
            self.web_base_url(),
            template.replace(&format!("{{{key}}}"), value)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = "domain = \"vereine.example\"\nlisten = \"127.0.0.1:8080\"\ndata_dir = \"d\"\nadmin_email = \"a@b\"\n";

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
        // §5.7.2: [instance] and [web] defaults.
        assert_eq!(config.instance.name, "Vereine im Saarland");
        assert_eq!(config.instance.region, "Saarland");
        assert_eq!(config.instance.country, "DE");
        assert_eq!(config.instance.timezone, "Europe/Berlin");
        assert!(config.instance.registration_open);
        assert_eq!(config.web.club, "/verein/{slug}");
        assert_eq!(config.web.event, "/termin/{uuid}");
        assert_eq!(config.web.note, "/mitteilung/{uuid}");
        assert_eq!(
            config.web.verify_email,
            "/registrieren/bestaetigen?token={token}"
        );
        assert_eq!(
            config.web.reset_password,
            "/passwort-zuruecksetzen?token={token}"
        );
        assert_eq!(config.web_base_url(), "https://vereine.example");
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

    /// Spec: §5.7.2 – `[web].base_url` defaults to `https://{domain}`
    /// (`http` in debug mode) and must have the same host as `domain`.
    #[test]
    fn web_base_url_defaults_and_host_validation() {
        // No [web] section: default derived from domain.
        let config = Config::parse(MINIMAL).unwrap();
        assert_eq!(config.web_base_url(), "https://vereine.example");
        let debug = Config::parse(&format!("{MINIMAL}debug = true\n")).unwrap();
        assert_eq!(debug.web_base_url(), "http://vereine.example");

        // Same host: accepted.
        let text = format!("{MINIMAL}[web]\nbase_url = \"https://vereine.example\"\n");
        assert!(Config::parse(&text).is_ok());

        // Different host: rejected (§5.4: Mastodon drops `url` on another host).
        let text = format!("{MINIMAL}[web]\nbase_url = \"https://ui.other.example\"\n");
        assert!(Config::parse(&text).is_err(), "foreign base_url host");
        let text = format!("{MINIMAL}[web]\nbase_url = \"not a url\"\n");
        assert!(Config::parse(&text).is_err(), "unparseable base_url");
    }

    /// Spec: §5.7.2 – path templates with `{slug}`, `{uuid}`, `{token}` are
    /// filled into the web UI URLs.
    #[test]
    fn web_url_templates_are_filled() {
        let config = Config::parse(MINIMAL).unwrap();
        assert_eq!(
            config.web_club_url("tv-musterdorf"),
            "https://vereine.example/verein/tv-musterdorf"
        );
        assert_eq!(
            config.web_event_url("3f6c1a9e-6b0e-4d5e-9a3c-2b1f0c9d8e7a"),
            "https://vereine.example/termin/3f6c1a9e-6b0e-4d5e-9a3c-2b1f0c9d8e7a"
        );
        assert_eq!(
            config.web_note_url("abc"),
            "https://vereine.example/mitteilung/abc"
        );
        assert_eq!(
            config.web_verify_email_url("tok123"),
            "https://vereine.example/registrieren/bestaetigen?token=tok123"
        );
        assert_eq!(
            config.web_reset_password_url("tok123"),
            "https://vereine.example/passwort-zuruecksetzen?token=tok123"
        );

        // Custom templates of another UI.
        let text = format!("{MINIMAL}[web]\nclub = \"/c/{{slug}}\"\n");
        let config = Config::parse(&text).unwrap();
        assert_eq!(
            config.web_club_url("tv-musterdorf"),
            "https://vereine.example/c/tv-musterdorf"
        );
    }
}
