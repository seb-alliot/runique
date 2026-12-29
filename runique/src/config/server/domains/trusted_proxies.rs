//! The proxies whose forwarded headers are believed.
use std::net::IpAddr;

use serde::{Deserialize, Serialize};

fn ip_in_cidr(ip: &IpAddr, network: &IpAddr, prefix_len: u8) -> bool {
    match (ip, network) {
        (IpAddr::V4(ip), IpAddr::V4(net)) => {
            if prefix_len == 0 {
                return true;
            }
            if prefix_len > 32 {
                return false;
            }
            let shift = 32 - prefix_len;
            let mask = if shift == 32 { 0u32 } else { u32::MAX << shift };
            (u32::from_be_bytes(ip.octets()) & mask) == (u32::from_be_bytes(net.octets()) & mask)
        }
        (IpAddr::V6(ip), IpAddr::V6(net)) => {
            if prefix_len == 0 {
                return true;
            }
            if prefix_len > 128 {
                return false;
            }
            let shift = 128 - prefix_len;
            let mask = if shift == 128 {
                0u128
            } else {
                u128::MAX << shift
            };
            (u128::from_be_bytes(ip.octets()) & mask) == (u128::from_be_bytes(net.octets()) & mask)
        }
        _ => false,
    }
}

/// Trusted proxy configuration stored on the engine.
///
/// Built via [`TrustedProxiesConfig`](super::TrustedProxiesConfig).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrustedProxies {
    /// Exact trusted IPs.
    exact: Vec<IpAddr>,
    /// Trusted CIDR ranges: (network address, prefix length).
    cidrs: Vec<(IpAddr, u8)>,
}

impl Default for TrustedProxies {
    fn default() -> Self {
        // RFC 1918 private networks + loopback — safe to trust as proxies
        Self {
            exact: vec![],
            cidrs: vec![
                ("127.0.0.0".parse().unwrap(), 8),    // IPv4 loopback
                ("10.0.0.0".parse().unwrap(), 8),     // Class A private
                ("172.16.0.0".parse().unwrap(), 12),  // Class B private
                ("192.168.0.0".parse().unwrap(), 16), // Class C private
                ("::1".parse().unwrap(), 128),        // IPv6 loopback
                ("fc00::".parse().unwrap(), 7),       // IPv6 unique local (fc00::/7)
            ],
        }
    }
}

impl TrustedProxies {
    /// Builds a trusted-proxy set from explicit exact IPs and CIDR ranges
    /// (each as a network address paired with its prefix length).
    pub fn new(exact: Vec<IpAddr>, cidrs: Vec<(IpAddr, u8)>) -> Self {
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
        self.cidrs.iter().any(|(_, prefix)| *prefix == 0)
    }

    /// Returns `true` if `ip` matches an exact trusted IP or falls inside one
    /// of the trusted CIDR ranges.
    pub fn is_trusted(&self, ip: &IpAddr) -> bool {
        if self.exact.contains(ip) {
            return true;
        }
        self.cidrs
            .iter()
            .any(|(net, prefix)| ip_in_cidr(ip, net, *prefix))
    }
}

#[cfg(test)]
#[path = "tests/trusted_proxies.rs"]
mod tests;
