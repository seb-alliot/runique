//! The hosts the server answers to, those sharing one session, its proxies.
mod linked_hosts;

pub(crate) use linked_hosts::LinkedHosts;
use serde::{Deserialize, Serialize};

use crate::{errors::build::BuildError, middleware::security::trusted_proxies::TrustedProxies};

/// Whose requests are answered, and whom the server believes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainsConfig {
    /// The hosts a request may name (`.site.com` for a domain and its
    /// subdomains, `*` for any), set with `.with_allowed_hosts()`.
    pub accepted_hosts: Vec<String>,
    /// Whether the host of a request is checked. `None` follows the mode: yes
    /// in production once a host is accepted, no in development.
    pub check_hosts: Option<bool>,
    /// Hosts whose visitors stay signed in from one to the other, set with
    /// `.share_session_between()`: all of them, the parent domain included.
    /// Empty: every host keeps its own session.
    pub hosts_sharing_session: Vec<String>,
    /// The proxies whose `X-Forwarded-For` is believed: none unless
    /// `.with_trusted_proxies()` says so.
    pub trusted_proxies: TrustedProxies,
}

/// Written by hand: `TrustedProxies::default()` believes the private networks,
/// and an app that declares no proxy believes nobody.
impl Default for DomainsConfig {
    fn default() -> Self {
        Self {
            accepted_hosts: Vec::new(),
            check_hosts: None,
            hosts_sharing_session: Vec::new(),
            trusted_proxies: TrustedProxies::none(),
        }
    }
}

impl DomainsConfig {
    /// Whether the host of a request is checked in this mode. An empty list
    /// checks only on request: it would refuse every request.
    #[must_use]
    pub fn checks_host(&self, dev: bool) -> bool {
        self.check_hosts
            .unwrap_or(!dev && !self.accepted_hosts.is_empty())
    }

    /// The accepted hosts and the linked ones.
    pub(crate) fn all_hosts(&self) -> Vec<String> {
        let linked = self.linked_hosts(false);
        self.accepted_hosts
            .iter()
            .cloned()
            .chain(linked.names().map(str::to_string))
            .collect()
    }

    pub(crate) fn linked_hosts(&self, dev: bool) -> LinkedHosts {
        LinkedHosts::new(&self.hosts_sharing_session, dev)
    }

    /// The domain the shared session cookie is given to.
    pub(crate) fn session_domain(&self) -> Option<String> {
        self.linked_hosts(false).parent().map(str::to_string)
    }

    pub(super) fn validate(&self) -> Result<(), BuildError> {
        self.linked_hosts(false).validate()?;
        if self.trusted_proxies.trusts_every_address() {
            return Err(BuildError::validation(
                "Trusted proxies: a /0 range (0.0.0.0/0, ::/0) trusts every address, so any \
                 client could forge X-Forwarded-For and dodge rate limits. List your reverse \
                 proxies instead: .proxy(\"203.0.113.5\") or .cidr(\"10.0.0.0/8\")",
            ));
        }
        Ok(())
    }
}
