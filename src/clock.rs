//! Startup clock check (§5.12): the server clock must be synchronised
//! (NTP, e.g. `systemd-timesyncd`), because inbound signatures are checked
//! against a ±1 h window (§5.5.4 step 4) and outgoing `Date` headers are
//! checked the same way by remote servers. `clubpub serve` logs a warning
//! at startup when `timedatectl` reports the clock as unsynchronised – best
//! effort, Linux only, never fails the start, and silent when the command
//! is missing (containers).
//!
//! Spec: §5.12 (clock)

/// Parses the output of `timedatectl show -p NTPSynchronized --value`:
/// `yes` → synchronized, `no` → not synchronized, anything else → unknown.
///
/// Spec: §5.12
pub fn parse_ntp_synchronized(output: &str) -> Option<bool> {
    match output.trim() {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    }
}

/// Best-effort clock check at startup: warns when the clock is reported as
/// unsynchronised. Never fails; no warning when `timedatectl` is missing
/// (containers) or the command fails.
///
/// Spec: §5.12 (clock)
pub async fn warn_if_unsynchronized() {
    let output = match tokio::process::Command::new("timedatectl")
        .args(["show", "-p", "NTPSynchronized", "--value"])
        .output()
        .await
    {
        Ok(output) => output,
        Err(_) => return, // command missing (e.g. containers)
    };
    if !output.status.success() {
        return;
    }
    if parse_ntp_synchronized(&String::from_utf8_lossy(&output.stdout)) == Some(false) {
        tracing::warn!(
            "system clock is not NTP-synchronised (timedatectl NTPSynchronized=no); \
             inbound HTTP signatures are checked against a ±1 h window (§5.5.4 step 4) and \
             outgoing Date headers are checked the same way by remote servers"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_timedatectl_value() {
        assert_eq!(parse_ntp_synchronized("yes\n"), Some(true));
        assert_eq!(parse_ntp_synchronized("no\n"), Some(false));
        assert_eq!(parse_ntp_synchronized("no"), Some(false));
        assert_eq!(parse_ntp_synchronized(""), None);
        assert_eq!(parse_ntp_synchronized("unknown\n"), None);
    }
}
