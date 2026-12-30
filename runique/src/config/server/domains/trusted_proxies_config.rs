//! Trusted proxies configuration passed via closure to the builder.
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use super::{Cidr, TrustedProxies};

/// Loopback and private networks (RFC 1918, IPv6 unique local).
const PRIVATE_NETWORKS: [Option<Cidr>; 6] = [
    Cidr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 0)), 8),
    Cidr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 0)), 8),
    Cidr::new(IpAddr::V4(Ipv4Addr::new(172, 16, 0, 0)), 12),
    Cidr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 0, 0)), 16),
    Cidr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), 128),
    Cidr::new(IpAddr::V6(Ipv6Addr::new(0xfc00, 0, 0, 0, 0, 0, 0, 0)), 7),
];

// ═══════════════════════════════════════════════════════════════
// TrustedProxiesConfig
// ═══════════════════════════════════════════════════════════════
//
// Used exclusively in the `with_trusted_proxies` closure:
//
//   .middleware(|m| {
//       m.with_trusted_proxies(|t| {
//           t.private_networks()
//            .proxy("203.0.113.5")
//       })
//   })
//
// The closure starts empty: nothing is trusted. Add sources explicitly —
// `private_networks()` for nginx same-machine, Docker or Kubernetes, `cidr` or
// `proxy` for a specific range or address. Without `with_trusted_proxies` the
// app trusts no forwarded header at all.
//
// METHODS:
//   .private_networks()           — add 127/8, 10/8, 172.16/12, 192.168/16, ::1, fc00::/7
//   .proxy("1.2.3.4")             — trust a single IP
//   .cidr("10.0.0.0/8")          — trust a CIDR range
//   .none()                       — reset to trusting nothing (clears the chain)
//
// ═══════════════════════════════════════════════════════════════

/// Trusted proxies configuration, passed via closure to `.with_trusted_proxies(|t| { ... })`.
///
/// Starts empty: nothing is trusted. Add trusted sources with
/// `.private_networks()`, `.cidr(...)` or `.proxy(...)`.
///
/// # Example: behind nginx on the same machine
/// ```rust,ignore
/// m.with_trusted_proxies(|t| t.private_networks())
/// ```
///
/// # Example: specific cloud proxy IP
/// ```rust,ignore
/// .middleware(|m| {
///     m.with_trusted_proxies(|t| {
///         t.private_networks()
///          .proxy("203.0.113.5")
///     })
/// })
/// ```
///
/// Direct exposure to the internet (no proxy) needs no call: trusting nothing
/// is the default. `.none()` clears entries already added in the same closure.
#[derive(Default)]
pub struct TrustedProxiesConfig {
    exact: Vec<IpAddr>,
    cidrs: Vec<Cidr>,
    /// The values that are neither an address nor a range, told at startup.
    refused: Vec<String>,
}

impl TrustedProxiesConfig {
    // ═══════════════════════════════════════════════════
    // CONFIG METHODS
    // ═══════════════════════════════════════════════════

    /// Adds RFC 1918 private networks and loopback as trusted proxies.
    ///
    /// Covers: `127.0.0.0/8`, `10.0.0.0/8`, `172.16.0.0/12`,
    /// `192.168.0.0/16`, `::1/128`, `fc00::/7`.
    pub fn private_networks(mut self) -> Self {
        for range in PRIVATE_NETWORKS.into_iter().flatten() {
            self.trust(range);
        }
        self
    }

    /// Trusts a specific IP address as a proxy. A value that isn't one is left
    /// out, and the start warns about it.
    ///
    /// # Example
    /// ```rust,ignore
    /// t.proxy("203.0.113.5")
    /// ```
    pub fn proxy(mut self, ip: impl AsRef<str>) -> Self {
        let ip = ip.as_ref();
        match ip.parse::<IpAddr>() {
            Ok(address) if self.exact.contains(&address) => {}
            Ok(address) => self.exact.push(address),
            Err(_) => self.refused.push(ip.to_string()),
        }
        self
    }

    /// Trusts a CIDR range as a proxy source. A value that isn't one is left
    /// out, and the start warns about it.
    ///
    /// # Example
    /// ```rust,ignore
    /// t.cidr("10.0.0.0/8")
    /// ```
    pub fn cidr(mut self, cidr: impl AsRef<str>) -> Self {
        let cidr = cidr.as_ref();
        match cidr.parse() {
            Ok(range) => self.trust(range),
            Err(_) => self.refused.push(cidr.to_string()),
        }
        self
    }

    /// Clears every entry added so far in this closure, back to trusting
    /// nothing. The closure already starts empty, so this only matters to reset
    /// after a `private_networks()`/`cidr`/`proxy` earlier in the same chain.
    pub fn none(self) -> Self {
        Self::default()
    }

    // ═══════════════════════════════════════════════════
    // INTERNAL
    // ═══════════════════════════════════════════════════

    fn trust(&mut self, range: Cidr) {
        if !self.cidrs.contains(&range) {
            self.cidrs.push(range);
        }
    }

    /// The proxies to trust, and the values that name none.
    pub(crate) fn build(self) -> (TrustedProxies, Vec<String>) {
        (TrustedProxies::new(self.exact, self.cidrs), self.refused)
    }
}

#[cfg(test)]
#[path = "tests/trusted_proxies_config.rs"]
mod tests;
