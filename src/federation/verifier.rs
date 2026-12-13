//! URL verifier for the federation library: rejects blocked domains before
//! any remote request (exact host or subdomain of a `domain_block` row).
//!
//! The scheme/port/DNS checks of §5.12 (https on port 443 unless `debug`,
//! IP literals and private/loopback/link-local/CGNAT/ULA/multicast/unspecified
//! ranges) are done by the library itself in `FederationConfig::verify_url_valid`
//! before this verifier runs: non-`https` schemes and explicit ports are
//! rejected unless `debug`, IP-literal hosts have no `Url::domain()` and are
//! rejected, and in non-debug mode the host is DNS-resolved and private ranges
//! are rejected.
//!
//! TODO(§5.12): the DNS check and the actual request can race (DNS rebinding);
//! pinning the resolved IP for the request is a later task.
//!
//! Spec: §5.12 (SSRF), §5.5.4 step 1 (domain block), §5.11.5

use crate::db::blocks::domain_blocked;
use activitypub_federation::config::UrlVerifier;
use activitypub_federation::error::Error;
use async_trait::async_trait;
use sqlx::SqlitePool;
use url::Url;

/// Rejects URLs whose host is on the `domain_block` list (exact host or
/// subdomain) [Conv: Mastodon blocklist].
///
/// Spec: §5.12, §5.5.4 step 1, §5.11.5
#[derive(Clone)]
pub struct ClubUrlVerifier {
    db: SqlitePool,
    /// In debug mode the library already allows `http`/`localhost`; the
    /// blocklist applies in both modes.
    #[allow(dead_code)]
    debug: bool,
}

impl ClubUrlVerifier {
    /// Creates the verifier.
    ///
    /// Spec: §5.12
    pub fn new(db: SqlitePool, debug: bool) -> Self {
        Self { db, debug }
    }
}

#[async_trait]
impl UrlVerifier for ClubUrlVerifier {
    async fn verify(&self, url: &Url) -> Result<(), Error> {
        if let Some(host) = url.host_str() {
            if domain_blocked(&self.db, host)
                .await
                .map_err(|err| Error::Other(format!("domain blocklist lookup failed: {err}")))?
            {
                return Err(Error::UrlVerificationError("Domain is blocked"));
            }
        }
        Ok(())
    }
}

/// Returns `true` for addresses ClubPub never contacts outside `debug`:
/// private (RFC 1918), loopback, link-local, CGNAT (100.64.0.0/10),
/// multicast, broadcast and unspecified IPv4; loopback, unspecified,
/// multicast, unique-local (fc00::/7) and link-local (fe80::/10) IPv6, and
/// IPv4-mapped IPv6 addresses of forbidden IPv4 ranges.
///
/// Spec: §5.12 SSRF protection
pub fn is_forbidden_ip(ip: std::net::IpAddr) -> bool {
    use std::net::IpAddr;
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_multicast()
                || v4.is_broadcast()
                || v4.is_unspecified()
                || (a == 100 && (64..=127).contains(&b))
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_forbidden_ip(IpAddr::V4(v4));
            }
            let first = v6.segments()[0];
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (first & 0xfe00) == 0xfc00
                || (first & 0xffc0) == 0xfe80
        }
    }
}

/// Checks a delivery target before ClubPub POSTs to it. Inbox URLs come from
/// remote actor documents and may point anywhere, so deliveries need the
/// same protection as fetches: outside `debug` only `https`, no port other
/// than 443, a host name (no IP literal), and every resolved address outside
/// the forbidden ranges of [`is_forbidden_ip`].
///
/// TODO(§5.12): the resolved address is not pinned for the request (DNS
/// rebinding); slice P5.
///
/// Spec: §5.6 Delivery, §5.12 SSRF protection
pub async fn check_delivery_target(url: &Url, debug: bool) -> Result<(), String> {
    if debug {
        return Ok(());
    }
    if url.scheme() != "https" {
        return Err(format!("scheme {:?} not allowed", url.scheme()));
    }
    if url.port().is_some_and(|port| port != 443) {
        return Err("port other than 443 not allowed".to_owned());
    }
    let Some(domain) = url.domain() else {
        return Err("inbox host must be a domain name, not an IP literal".to_owned());
    };
    let addrs = tokio::net::lookup_host((domain, 443))
        .await
        .map_err(|err| format!("DNS lookup failed: {err}"))?;
    let mut any = false;
    for addr in addrs {
        any = true;
        if is_forbidden_ip(addr.ip()) {
            return Err(format!(
                "{domain} resolves to forbidden address {}",
                addr.ip()
            ));
        }
    }
    if !any {
        return Err(format!("{domain} has no address"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::IpAddr;

    #[test]
    fn forbidden_ranges() {
        for ip in [
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "127.0.0.1",
            "169.254.169.254",
            "100.64.0.1",
            "100.127.255.255",
            "224.0.0.1",
            "255.255.255.255",
            "0.0.0.0",
            "::1",
            "::",
            "ff02::1",
            "fc00::1",
            "fd12:3456::1",
            "fe80::1",
            "::ffff:10.0.0.1",
        ] {
            assert!(
                is_forbidden_ip(ip.parse::<IpAddr>().unwrap()),
                "{ip} must be forbidden"
            );
        }
        for ip in [
            "93.184.216.34",
            "100.128.0.1",
            "2a00:1450:4001::1",
            "::ffff:93.184.216.34",
        ] {
            assert!(
                !is_forbidden_ip(ip.parse::<IpAddr>().unwrap()),
                "{ip} must be allowed"
            );
        }
    }

    #[tokio::test]
    async fn delivery_target_checks() {
        for url in [
            "http://remote.example/inbox",
            "https://remote.example:8443/inbox",
            "https://127.0.0.1/inbox",
            "https://[::1]/inbox",
            "https://localhost/inbox",
        ] {
            let url = Url::parse(url).unwrap();
            assert!(
                check_delivery_target(&url, false).await.is_err(),
                "{url} must be rejected"
            );
        }
        let local = Url::parse("http://127.0.0.1:3000/inbox").unwrap();
        assert!(
            check_delivery_target(&local, true).await.is_ok(),
            "debug allows local http"
        );
    }
}
