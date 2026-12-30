//! The proxies whose forwarded headers are believed.
use std::net::IpAddr;

use serde::{Deserialize, Serialize};

use super::Cidr;

/// Trusted proxy configuration stored on the engine.
///
/// Built via [`TrustedProxiesConfig`](super::TrustedProxiesConfig).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrustedProxies {
    /// Exact trusted IPs.
    exact: Vec<IpAddr>,
    /// Trusted ranges.
    cidrs: Vec<Cidr>,
}

impl TrustedProxies {
    /// Builds a trusted-proxy set from exact IPs and ranges.
    pub fn new(exact: Vec<IpAddr>, cidrs: Vec<Cidr>) -> Self {
        Self { exact, cidrs }
    }

    /// No trusted proxies: forwarded headers (`X-Forwarded-For`,
    /// `X-Forwarded-Proto`) are never believed, so the direct peer is always the
    /// client. The default when the app declares no proxy: a same-network peer
    /// then can't spoof the client IP or scheme (SEC2). A proxy deployment opts
    /// back in with `with_trusted_proxies(...)`.
    pub fn none() -> Self {
        Self {
            exact: vec![],
            cidrs: vec![],
        }
    }

    /// `true` if a `/0` range is trusted: every address on the internet
    /// could then set `X-Forwarded-For`.
    pub(crate) fn trusts_every_address(&self) -> bool {
        self.cidrs.iter().any(Cidr::is_everything)
    }

    /// Returns `true` if `ip` matches an exact trusted IP or falls inside one
    /// of the trusted CIDR ranges.
    pub fn is_trusted(&self, ip: &IpAddr) -> bool {
        self.exact.contains(ip) || self.cidrs.iter().any(|range| range.contains(ip))
    }
}

#[cfg(test)]
#[path = "tests/trusted_proxies.rs"]
mod tests;
