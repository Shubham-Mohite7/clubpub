//! Configuration from a TOML file.
//!
//! Spec: §5.7 Operations, §5.7.2 Configuration

use serde::Deserialize;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};

/// File name of the SQLite database in the data directory.
pub const DATABASE_FILE: &str = "clubpub.sqlite";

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
    /// Optional `[limits]` section (defaults per spec §5.7.2).
    #[serde(default)]
    pub limits: LimitsConfig,
}

/// `[instance]` section: metadata of the instance.
///
/// Spec: §5.7.2 Configuration
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct InstanceConfig {
    /// Instance name (also the relay actor's `name`, §5.4.2).
    pub name: String,
    /// Instance description (shown by the UI, NodeInfo metadata).
    pub description: String,
    /// Region for `addressRegion` (§5.4.3, §5.4.1 `location.address`).
    pub region: String,
    /// Country for `addressCountry` (§5.4.3, §5.4.1 `location.address`).
    pub country: String,
    /// Default time zone of the instance (stored as
    /// `instance.default_timezone`, §5.3).
    pub timezone: String,
    /// Whether registration is open (NodeInfo `openRegistrations`, §5.2).
    pub registration_open: bool,
    /// Bounding box `[min_lon, min_lat, max_lon, max_lat]` of the region
    /// (§5.11.6).
    pub bbox: [f64; 4],
}

impl Default for InstanceConfig {
    fn default() -> Self {
        Self {
            name: "Vereine im Saarland".to_owned(),
            description: String::new(),
            region: "Saarland".to_owned(),
            country: "DE".to_owned(),
            timezone: "Europe/Berlin".to_owned(),
            registration_open: true,
            bbox: [6.35, 49.1, 7.41, 49.64],
        }
    }
}

/// `[web]` section: URLs of the web UI (ADR 0009). The paths are templates
/// with `{slug}`, `{uuid}`, `{token}` and `{id}` (= `actor.id`).
///
/// Spec: §5.7.2 Configuration
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct WebConfig {
    /// Base URL of the web UI; empty = derived from `domain`. Must equal
    /// `{base_url}` exactly: `scheme://domain` only, no path, no trailing
    /// slash, no port (§5.3, §5.7.2).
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
    /// Login page.
    pub login: String,
    /// "Forgot password" page.
    pub forgot_password: String,
    /// Admin club detail page template (`{id}` = `actor.id`).
    pub admin_club: String,
    /// Admin reports page.
    pub admin_reports: String,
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
            login: "/anmelden".to_owned(),
            forgot_password: "/passwort-vergessen".to_owned(),
            admin_club: "/admin/vereine/{id}".to_owned(),
            admin_reports: "/admin/meldungen".to_owned(),
        }
    }
}

/// `[limits]` section: inbound limits and delivery concurrency. The
/// `trusted_proxies` entries must be IP addresses (the reverse proxy's
/// addresses); an entry that does not parse fails configuration loading.
///
/// Spec: §5.7.2 Configuration, §5.12
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct LimitsConfig {
    /// Global concurrency of the delivery worker (§5.6).
    pub delivery_concurrency: usize,
    /// Per-host concurrency of the delivery worker (§5.6).
    pub delivery_per_host: usize,
    /// Inbox requests per minute per client IP (§5.12) → `429`.
    pub inbox_per_minute_per_ip: u32,
    /// Peers whose `X-Forwarded-For` header is honoured (§5.12, §5.7.4
    /// Caddy). IP addresses only, validated by the `IpAddr` deserializer.
    pub trusted_proxies: Vec<IpAddr>,
}

impl Default for LimitsConfig {
    fn default() -> Self {
        Self {
            delivery_concurrency: 16,
            delivery_per_host: 2,
            inbox_per_minute_per_ip: 60,
            trusted_proxies: vec![
                IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
                IpAddr::V6(std::net::Ipv6Addr::LOCALHOST),
            ],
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
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-');
        anyhow::ensure!(
            valid_domain,
            "domain must be a plain lowercase host name without scheme and port: {:?}",
            self.domain
        );
        // §5.7.2, §5.3: [web].base_url must equal `{base_url}` exactly
        // (scheme://domain, no path, no trailing slash, no port).
        if !self.web.base_url.is_empty() {
            anyhow::ensure!(
                self.web.base_url == self.base_url(),
                "[web].base_url must equal {{base_url}} ({}) exactly – no path, no \
                 trailing slash, no port, no other scheme or host; got {:?}",
                self.base_url(),
                self.web.base_url
            );
        }
        // §5.7.2, §5.11.6: bbox = [min_lon, min_lat, max_lon, max_lat], four
        // finite numbers with min < max, lon in −180..=180, lat in −90..=90.
        let [min_lon, min_lat, max_lon, max_lat] = self.instance.bbox;
        anyhow::ensure!(
            self.instance.bbox.iter().all(|v| v.is_finite()),
            "[instance].bbox must be finite: {:?}",
            self.instance.bbox
        );
        anyhow::ensure!(
            min_lon < max_lon && min_lat < max_lat,
            "[instance].bbox must be [min_lon, min_lat, max_lon, max_lat] with min < max: {:?}",
            self.instance.bbox
        );
        anyhow::ensure!(
            (-180.0..=180.0).contains(&min_lon) && (-180.0..=180.0).contains(&max_lon),
            "[instance].bbox longitude out of −180..=180: {:?}",
            self.instance.bbox
        );
        anyhow::ensure!(
            (-90.0..=90.0).contains(&min_lat) && (-90.0..=90.0).contains(&max_lat),
            "[instance].bbox latitude out of −90..=90: {:?}",
            self.instance.bbox
        );
        Ok(())
    }

    /// Path of the SQLite database.
    pub fn database_path(&self) -> PathBuf {
        self.data_dir.join(DATABASE_FILE)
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

    /// Web UI URL of the login page (`login` template).
    ///
    /// Spec: §5.7.2 Configuration (`[web]`), §5.11.2
    pub fn web_login_url(&self) -> String {
        self.web_path(&self.web.login)
    }

    /// Web UI URL of the "forgot password" page (`forgot_password` template).
    ///
    /// Spec: §5.7.2 Configuration (`[web]`), §5.11.2
    pub fn web_forgot_password_url(&self) -> String {
        self.web_path(&self.web.forgot_password)
    }

    /// Web UI URL of an admin club detail page (`admin_club` template with
    /// `{id}` = `actor.id`).
    ///
    /// Spec: §5.7.2 Configuration (`[web]`), §5.10.3
    pub fn web_admin_club_url(&self, id: i64) -> String {
        self.web_url(&self.web.admin_club, "id", &id.to_string())
    }

    /// Web UI URL of the admin reports page (`admin_reports` template).
    ///
    /// Spec: §5.7.2 Configuration (`[web]`), §5.10.3
    pub fn web_admin_reports_url(&self) -> String {
        self.web_path(&self.web.admin_reports)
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

    /// `[web]` path template without placeholders.
    fn web_path(&self, template: &str) -> String {
        format!("{}{template}", self.web_base_url())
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
        assert_eq!(config.instance.description, "");
        assert_eq!(config.instance.region, "Saarland");
        assert_eq!(config.instance.country, "DE");
        assert_eq!(config.instance.timezone, "Europe/Berlin");
        assert!(config.instance.registration_open);
        assert_eq!(config.instance.bbox, [6.35, 49.1, 7.41, 49.64]);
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
        assert_eq!(config.web.login, "/anmelden");
        assert_eq!(config.web.forgot_password, "/passwort-vergessen");
        assert_eq!(config.web.admin_club, "/admin/vereine/{id}");
        assert_eq!(config.web.admin_reports, "/admin/meldungen");
        assert_eq!(config.web_base_url(), "https://vereine.example");
        // §5.7.2: [limits] defaults.
        assert_eq!(config.limits.delivery_concurrency, 16);
        assert_eq!(config.limits.delivery_per_host, 2);
        assert_eq!(config.limits.inbox_per_minute_per_ip, 60);
        assert_eq!(
            config.limits.trusted_proxies,
            vec![
                IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
                IpAddr::V6(std::net::Ipv6Addr::LOCALHOST)
            ]
        );
    }

    /// Spec: §5.7.2 – `[limits]` entries of `trusted_proxies` must be IP
    /// addresses; anything else is rejected when the configuration loads.
    #[test]
    fn limits_trusted_proxies_must_be_ip_addresses() {
        assert!(Config::parse(MINIMAL).is_ok(), "default proxies");
        let ok = format!(
            "{MINIMAL}[limits]\ntrusted_proxies = [\"10.0.0.1\", \"::1\"]\ninbox_per_minute_per_ip = 120\n"
        );
        let config = Config::parse(&ok).unwrap();
        assert_eq!(config.limits.inbox_per_minute_per_ip, 120);
        assert_eq!(
            config.limits.trusted_proxies,
            vec![
                IpAddr::V4("10.0.0.1".parse().unwrap()),
                IpAddr::V6("::1".parse().unwrap())
            ]
        );
        for bad in ["caddy.local", "127.0.0.1/8", ""] {
            let text = format!("{MINIMAL}[limits]\ntrusted_proxies = [\"{bad}\"]\n");
            assert!(
                Config::parse(&text).is_err(),
                "{bad:?} must be rejected as a trusted proxy"
            );
        }
    }

    #[test]
    fn domain_with_scheme_or_port_is_rejected() {
        for domain in [
            "https://vereine.example",
            "vereine.example:8080",
            "",
            "Vereine.example",
        ] {
            let text = format!(
                "domain = {domain:?}\nlisten = \"127.0.0.1:8080\"\ndata_dir = \"d\"\nadmin_email = \"a@b\"\n"
            );
            assert!(Config::parse(&text).is_err(), "{domain} should be invalid");
        }
    }

    /// Spec: §5.7.2, §5.3 – `[web].base_url` defaults to `{base_url}`
    /// (`https://{domain}`, `http` in debug) and must equal it **exactly**:
    /// no path, no trailing slash, no port, no other scheme or host.
    #[test]
    fn web_base_url_must_equal_base_url_exactly() {
        // No [web] section: default derived from domain.
        let config = Config::parse(MINIMAL).unwrap();
        assert_eq!(config.web_base_url(), "https://vereine.example");
        let debug = Config::parse(&format!("{MINIMAL}debug = true\n")).unwrap();
        assert_eq!(debug.web_base_url(), "http://vereine.example");

        // Exact match: accepted (https normally, http in debug).
        let text = format!("{MINIMAL}[web]\nbase_url = \"https://vereine.example\"\n");
        assert!(Config::parse(&text).is_ok(), "exact match");
        let text = format!("{MINIMAL}debug = true\n[web]\nbase_url = \"http://vereine.example\"\n");
        assert!(Config::parse(&text).is_ok(), "exact match in debug");

        for bad in [
            "https://vereine.example/",     // trailing slash
            "https://vereine.example/ui",   // path
            "http://vereine.example",       // other scheme (not debug)
            "https://vereine.example:8443", // port
            "https://ui.other.example",     // other host
            "not a url",
        ] {
            let text = format!("{MINIMAL}[web]\nbase_url = {bad:?}\n");
            assert!(Config::parse(&text).is_err(), "{bad} must be rejected");
        }
        // In debug, https is the wrong scheme.
        let text =
            format!("{MINIMAL}debug = true\n[web]\nbase_url = \"https://vereine.example\"\n");
        assert!(Config::parse(&text).is_err(), "https rejected in debug");
    }

    /// Spec: §5.7.2, §5.11.6 – `[instance] bbox` = [min_lon, min_lat, max_lon,
    /// max_lat], 4 finite numbers, min < max, lon −180..180, lat −90..90.
    #[test]
    fn instance_bbox_is_validated() {
        assert!(Config::parse(MINIMAL).is_ok(), "default bbox");
        let ok = format!("{MINIMAL}[instance]\nbbox = [6.0, 49.0, 8.0, 50.0]\n");
        assert!(Config::parse(&ok).is_ok());

        for bad in [
            "[8.0, 49.0, 6.0, 50.0]",     // min_lon > max_lon
            "[6.0, 50.0, 8.0, 49.0]",     // min_lat > max_lat
            "[200.0, 49.0, 201.0, 50.0]", // lon out of range
            "[6.0, -95.0, 8.0, 50.0]",    // lat out of range
            "[nan, 49.0, 8.0, 50.0]",     // not finite
            "[6.0, 49.0, 8.0]",           // only 3 numbers
        ] {
            let text = format!("{MINIMAL}[instance]\nbbox = {bad}\n");
            assert!(Config::parse(&text).is_err(), "{bad} must be rejected");
        }
    }

    /// Spec: §5.7.2 – path templates with `{slug}`, `{uuid}`, `{token}` and
    /// `{id}` are filled into the web UI URLs.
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
        assert_eq!(config.web_login_url(), "https://vereine.example/anmelden");
        assert_eq!(
            config.web_forgot_password_url(),
            "https://vereine.example/passwort-vergessen"
        );
        assert_eq!(
            config.web_admin_club_url(42),
            "https://vereine.example/admin/vereine/42"
        );
        assert_eq!(
            config.web_admin_reports_url(),
            "https://vereine.example/admin/meldungen"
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
