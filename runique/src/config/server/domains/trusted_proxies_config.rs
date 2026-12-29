//! Trusted proxies configuration passed via closure to the builder.
use std::net::IpAddr;

use super::TrustedProxies;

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
    cidrs: Vec<(IpAddr, u8)>,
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
        let private: Vec<(IpAddr, u8)> = vec![
            ("127.0.0.0".parse().unwrap(), 8),
            ("10.0.0.0".parse().unwrap(), 8),
            ("172.16.0.0".parse().unwrap(), 12),
            ("192.168.0.0".parse().unwrap(), 16),
            ("::1".parse().unwrap(), 128),
            ("fc00::".parse().unwrap(), 7),
        ];
        for entry in private {
            if !self.cidrs.contains(&entry) {
                self.cidrs.push(entry);
            }
        }
        self
    }

    /// Trusts a specific IP address as a proxy.
    ///
    /// # Example
    /// ```rust,ignore
    /// t.proxy("203.0.113.5")
    /// ```
    pub fn proxy(mut self, ip: impl AsRef<str>) -> Self {
        if let Ok(addr) = ip.as_ref().parse::<IpAddr>()
            && !self.exact.contains(&addr)
        {
            self.exact.push(addr);
        }
        self
    }

    /// Trusts a CIDR range as a proxy source.
    ///
    /// # Example
    /// ```rust,ignore
    /// t.cidr("10.0.0.0/8")
    /// ```
    pub fn cidr(mut self, cidr: impl AsRef<str>) -> Self {
        if let Some((net, prefix)) = parse_cidr(cidr.as_ref()) {
            let entry = (net, prefix);
            if !self.cidrs.contains(&entry) {
                self.cidrs.push(entry);
            }
        }
        self
    }

    /// Clears every entry added so far in this closure, back to trusting
    /// nothing. The closure already starts empty, so this only matters to reset
    /// after a `private_networks()`/`cidr`/`proxy` earlier in the same chain.
    pub fn none(self) -> Self {
        Self {
            exact: vec![],
            cidrs: vec![],
        }
    }

    // ═══════════════════════════════════════════════════
    // INTERNAL
    // ═══════════════════════════════════════════════════

    pub(crate) fn build(self) -> TrustedProxies {
        TrustedProxies::new(self.exact, self.cidrs)
    }
}

fn parse_cidr(s: &str) -> Option<(IpAddr, u8)> {
    let (ip_str, prefix_str) = s.split_once('/')?;
    let ip: IpAddr = ip_str.trim().parse().ok()?;
    let prefix: u8 = prefix_str.trim().parse().ok()?;
    Some((ip, prefix))
}

#[cfg(test)]
#[path = "tests/trusted_proxies_config.rs"]
mod tests;
