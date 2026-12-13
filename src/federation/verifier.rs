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
