//! The hosts a request may name.
use serde::{Deserialize, Serialize};

use crate::translation::t;

/// Host validation policy: allowlist with wildcard support (`.domain.fr`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HostPolicy {
    /// List of allowed hosts (exact or wildcard prefixed by `.`).
    pub allowed_hosts: Vec<String>,
    /// Enables or disables validation. If `false`, all requests pass.
    pub enabled: bool,
}

/// `host` as it is compared: a host name is case-insensitive, `example.com.`
/// (the fully qualified form) names the same host as `example.com`, and the
/// port says nothing of the site.
pub(crate) fn normalize_host(host: &str) -> String {
    let bare = if host.starts_with('[') {
        // No `]` (e.g. `Host: [::1`): kept whole, it matches no entry.
        host.find(']').map_or(host, |end| &host[..=end])
    } else {
        host.split(':').next().unwrap_or(host)
    };
    bare.strip_suffix('.').unwrap_or(bare).to_ascii_lowercase()
}

impl HostPolicy {
    /// Creates a policy from an explicit allowlist and enabled flag.
    pub fn new(allowed_hosts: Vec<String>, enabled: bool) -> Self {
        Self {
            allowed_hosts,
            enabled,
        }
    }
    /// Checks `host` (its port and IPv6 brackets are stripped first) against
    /// the allowlist. An entry of `*` matches anything; an entry prefixed
    /// with `.` matches that suffix and any subdomain of it, but not
    /// look-alike domains (e.g. `.exemple.com` does not match
    /// `malicious-exemple.com`). Does not consult `enabled`: that gate is
    /// applied by the caller (see `HostPolicy::validate` and the middleware).
    #[must_use]
    pub fn is_host_allowed(&self, host: &str) -> bool {
        let host = normalize_host(host);

        self.allowed_hosts.iter().any(|allowed_raw| {
            let allowed = allowed_raw.trim();

            if allowed == "*" {
                return true;
            }

            // An empty host (`Host: .`, a stray comma in the list) matches nothing.
            if host.is_empty() {
                return false;
            }

            // normalization on allowed side too
            let allowed_host = normalize_host(allowed);

            if let Some(suffix) = allowed_host.strip_prefix('.') {
                host == suffix
                    || (host.ends_with(allowed_host.as_str())
                        && host.as_bytes()[host.len().saturating_sub(allowed_host.len())] == b'.')
            } else {
                allowed_host == host
            }
        })
    }

    pub(crate) fn make_error_message(&self, _host: &str) -> String {
        t(runique_i18n::keys::framework::middleware::error::BAD_REQUEST).into_owned()
    }
}

#[cfg(test)]
#[path = "tests/host_policy.rs"]
mod tests;
