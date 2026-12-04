use std::net::{IpAddr, Ipv4Addr};

use axum::{body::Body, extract::State, http::Request, middleware::Next, response::Response};
use serde::{Deserialize, Serialize};

/// Real client IP extracted from the request after proxy chain validation.
///
/// Injected into extensions by `trusted_proxies_middleware`.
/// Access in handlers via `Extension<ClientIp>`.
#[derive(Clone, Debug, Copy)]
pub struct ClientIp(pub IpAddr);

// ─── CIDR helper ─────────────────────────────────────────────────────────────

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

/// Normalizes IPv4-mapped IPv6 addresses (`::ffff:a.b.c.d`) to plain IPv4 so a
/// dual-stack socket's mapped peers still match the IPv4 trusted-proxy CIDRs.
/// Uses `to_ipv4_mapped` (not `to_ipv4`) so genuine IPv6 like `::1` is left intact.
fn canonicalize_ip(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => IpAddr::V4(v4),
            None => IpAddr::V6(v6),
        },
        v4 => v4,
    }
}

// ─── TrustedProxies ──────────────────────────────────────────────────────────

/// Trusted proxy configuration stored on the engine.
///
/// Built via [`TrustedProxiesConfig`](crate::middleware::TrustedProxiesConfig).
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

    /// No trusted proxies — forwarded headers (`X-Forwarded-For`,
    /// `X-Forwarded-Proto`) are never believed. Use for direct internet exposure;
    /// auto-selected when Runique terminates TLS itself (ACME edge, no proxy).
    pub fn none() -> Self {
        Self {
            exact: vec![],
            cidrs: vec![],
        }
    }

    /// The default trusted-proxy set when the app didn't configure one explicitly.
    ///
    /// - Not an ACME edge → trust the private ranges ([`default`](Self::default)):
    ///   assumes a reverse proxy on a private network (nginx same-host, Docker,
    ///   k8s), the common deployment.
    /// - ACME edge (`acme_edge = true`) → [`none`](Self::none): Runique terminates
    ///   TLS itself, so there is provably no proxy in front. Trusting private-range
    ///   `X-Forwarded-*` there would let a same-network client spoof the client IP
    ///   or scheme (SEC2), so nothing is trusted.
    ///
    /// An explicit `with_trusted_proxies(...)` always overrides this.
    pub fn default_for_edge(acme_edge: bool) -> Self {
        if acme_edge {
            Self::none()
        } else {
            Self::default()
        }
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

    /// Extracts the real client IP from the request.
    ///
    /// Algorithm:
    ///   1. If the direct connection IP (conn_ip) is not trusted, return it directly.
    ///   2. Otherwise, parse `X-Forwarded-For` and walk from right to left,
    ///      skipping trusted proxies, to find the first untrusted IP.
    ///   3. If all XFF entries are trusted, fall back to the direct peer.
    pub fn extract_client_ip(&self, req: &Request<Body>, conn_ip: Option<IpAddr>) -> IpAddr {
        // No socket peer info (tests / non-socket contexts): we cannot verify the
        // request actually transited a trusted proxy, so X-Forwarded-For — which is
        // fully client-controlled — must NOT be trusted. Return loopback without
        // ever reading the header, so a missing ConnectInfo can't enable spoofing.
        let Some(conn_ip_value) = conn_ip else {
            return IpAddr::V4(Ipv4Addr::LOCALHOST);
        };
        let conn_ip_value = canonicalize_ip(conn_ip_value);

        // Direct connection from a non-proxy: the peer IS the client, ignore XFF.
        if !self.is_trusted(&conn_ip_value) {
            return conn_ip_value;
        }

        // Every `X-Forwarded-For` line, in order: a proxy that adds its own line
        // instead of extending the client's leaves the client's first, and
        // reading that one alone would take the forged address for the client.
        let xff: Vec<&str> = req
            .headers()
            .get_all("x-forwarded-for")
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|s| s.split(','))
            .map(str::trim)
            .collect();

        // Walk from rightmost (last proxy) to leftmost (client)
        for entry in xff.iter().rev() {
            // An entry that isn't an address (`ip:port`, anything else) hides
            // which hop wrote it. Skipping it would hand the choice to the next
            // one on the left, which the client may have written itself.
            let Ok(ip) = entry.parse::<IpAddr>() else {
                return conn_ip_value;
            };
            let ip = canonicalize_ip(ip);
            if !self.is_trusted(&ip) {
                return ip;
            }
        }

        // An all-trusted chain contains no verifiable client address.
        conn_ip_value
    }
}

// ─── Middleware ───────────────────────────────────────────────────────────────

use crate::utils::aliases::AEngine;

/// Resolves the real client IP via `TrustedProxies::extract_client_ip` and
/// inserts it into the request extensions as `ClientIp`, for downstream
/// extraction with `Extension<ClientIp>`.
pub async fn trusted_proxies_middleware(
    State(engine): State<AEngine>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    use std::net::SocketAddr;

    use axum::extract::ConnectInfo;

    let conn_ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip());

    let client_ip = engine
        .security
        .trusted_proxies
        .extract_client_ip(&req, conn_ip);
    req.extensions_mut().insert(ClientIp(client_ip));
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    fn req_with_xff(xff: Option<&str>) -> Request<Body> {
        let mut b = Request::builder();
        if let Some(v) = xff {
            b = b.header("x-forwarded-for", v);
        }
        b.body(Body::empty()).unwrap()
    }

    /// A proxy that appends its own `X-Forwarded-For` line keeps the client's
    /// forged one first: every line is read, the proxy's last.
    #[test]
    fn a_forged_first_line_never_wins_over_the_proxys_own_line() {
        let tp = TrustedProxies::default_for_edge(false);
        let req = Request::builder()
            .header("x-forwarded-for", "9.9.9.9")
            .header("x-forwarded-for", "203.0.113.7")
            .body(Body::empty())
            .unwrap();
        assert_eq!(
            tp.extract_client_ip(&req, Some(ip("10.0.0.1"))),
            ip("203.0.113.7")
        );
        // One line extended by the proxy: unchanged.
        let req = req_with_xff(Some("9.9.9.9, 10.0.0.2"));
        assert_eq!(
            tp.extract_client_ip(&req, Some(ip("10.0.0.1"))),
            ip("9.9.9.9")
        );
        // Every address trusted: the peer.
        let req = Request::builder()
            .header("x-forwarded-for", "10.0.0.3")
            .header("x-forwarded-for", "10.0.0.2")
            .body(Body::empty())
            .unwrap();
        assert_eq!(
            tp.extract_client_ip(&req, Some(ip("10.0.0.1"))),
            ip("10.0.0.1")
        );
    }

    /// `forged, real:port`: the proxy wrote the real client with its port.
    /// Skipping that entry would take the forged address for the client.
    #[test]
    fn an_entry_that_is_not_an_address_stops_the_walk_at_the_peer() {
        let tp = TrustedProxies::default_for_edge(false);
        let peer = ip("10.0.0.1");
        for xff in ["9.9.9.9, 203.0.113.7:4711", "9.9.9.9, unknown", "9.9.9.9,"] {
            let req = req_with_xff(Some(xff));
            assert_eq!(tp.extract_client_ip(&req, Some(peer)), peer, "{xff}");
        }
        // Left of the first untrusted address, nothing is read: garbage there changes nothing.
        let req = req_with_xff(Some("unknown, 203.0.113.7"));
        assert_eq!(tp.extract_client_ip(&req, Some(peer)), ip("203.0.113.7"));
    }

    // ── default_for_edge (SEC2 — edge-aware default) ─────────────────

    #[test]
    fn default_for_edge_trusts_private_ranges_behind_proxy() {
        // Not an ACME edge → private ranges trusted (behind-proxy default).
        let tp = TrustedProxies::default_for_edge(false);
        assert!(tp.is_trusted(&ip("10.0.0.1")), "10/8 trusted behind proxy");
        assert!(tp.is_trusted(&ip("127.0.0.1")), "loopback trusted");
    }

    #[test]
    fn default_for_edge_trusts_nothing_when_acme_edge() {
        // ACME edge → no proxy in front → forwarded headers never trusted (SEC2).
        let tp = TrustedProxies::default_for_edge(true);
        assert!(
            !tp.is_trusted(&ip("10.0.0.1")),
            "private-range peer must NOT be trusted in edge mode"
        );
        assert!(
            !tp.is_trusted(&ip("127.0.0.1")),
            "loopback not trusted in edge mode"
        );
    }

    #[test]
    fn edge_mode_ignores_spoofed_xff() {
        // End-to-end: in edge mode a same-network peer can't spoof the client IP.
        let tp = TrustedProxies::default_for_edge(true);
        let req = req_with_xff(Some("1.2.3.4"));
        // Peer is a private IP (would be trusted by the old default); in edge mode
        // it's untrusted, so XFF is ignored and the real peer is returned.
        assert_eq!(
            tp.extract_client_ip(&req, Some(ip("10.0.0.9"))),
            ip("10.0.0.9")
        );
    }

    // ── canonicalize_ip ──────────────────────────────────────────────

    #[test]
    fn canonicalize_maps_ipv4_mapped_v6() {
        assert_eq!(canonicalize_ip(ip("::ffff:10.0.0.5")), ip("10.0.0.5"));
        assert_eq!(canonicalize_ip(ip("::ffff:8.8.8.8")), ip("8.8.8.8"));
    }

    #[test]
    fn canonicalize_leaves_plain_ipv4_untouched() {
        assert_eq!(canonicalize_ip(ip("1.2.3.4")), ip("1.2.3.4"));
    }

    #[test]
    fn canonicalize_leaves_genuine_ipv6_untouched() {
        // ::1 must NOT become 0.0.0.1 — that is the `to_ipv4()` trap we avoid.
        assert_eq!(canonicalize_ip(ip("::1")), ip("::1"));
        assert_eq!(canonicalize_ip(ip("2001:db8::1")), ip("2001:db8::1"));
    }

    // ── extract_client_ip: no ConnectInfo (anti-spoofing fallback) ───

    #[test]
    fn no_conn_info_never_trusts_xff() {
        let tp = TrustedProxies::default();
        // A forged XFF must NOT be honored when the peer IP is unknown.
        let req = req_with_xff(Some("9.9.9.9"));
        assert_eq!(tp.extract_client_ip(&req, None), ip("127.0.0.1"));
    }

    // ── extract_client_ip: direct (untrusted) connection ─────────────

    #[test]
    fn direct_untrusted_peer_ignores_xff() {
        let tp = TrustedProxies::default();
        let req = req_with_xff(Some("9.9.9.9")); // spoof attempt
        assert_eq!(
            tp.extract_client_ip(&req, Some(ip("8.8.8.8"))),
            ip("8.8.8.8")
        );
    }

    // ── extract_client_ip: behind a trusted proxy ────────────────────

    #[test]
    fn trusted_proxy_uses_xff_client() {
        let tp = TrustedProxies::default();
        let req = req_with_xff(Some("9.9.9.9"));
        assert_eq!(
            tp.extract_client_ip(&req, Some(ip("10.0.0.1"))),
            ip("9.9.9.9")
        );
    }

    #[test]
    fn trusted_proxy_walks_right_to_left() {
        let tp = TrustedProxies::default();
        // "<client>, <internal hop>" → real client is the leftmost untrusted entry.
        let req = req_with_xff(Some("9.9.9.9, 10.0.0.2"));
        assert_eq!(
            tp.extract_client_ip(&req, Some(ip("10.0.0.1"))),
            ip("9.9.9.9")
        );
    }

    #[test]
    fn trusted_proxy_no_xff_returns_peer() {
        let tp = TrustedProxies::default();
        let req = req_with_xff(None);
        assert_eq!(
            tp.extract_client_ip(&req, Some(ip("10.0.0.1"))),
            ip("10.0.0.1")
        );
    }

    #[test]
    fn all_xff_trusted_returns_direct_peer() {
        let tp = TrustedProxies::default();
        let req = req_with_xff(Some("10.0.0.9, 10.0.0.2"));
        assert_eq!(
            tp.extract_client_ip(&req, Some(ip("10.0.0.1"))),
            ip("10.0.0.1")
        );
    }

    // ── dual-stack: IPv4-mapped peer / XFF entries ───────────────────

    #[test]
    fn ipv4_mapped_proxy_is_recognized_as_trusted() {
        let tp = TrustedProxies::default();
        // Dual-stack socket: the 10.0.0.1 proxy arrives as ::ffff:10.0.0.1.
        // Before canonicalization this was seen as untrusted → XFF dropped.
        let req = req_with_xff(Some("9.9.9.9"));
        assert_eq!(
            tp.extract_client_ip(&req, Some(ip("::ffff:10.0.0.1"))),
            ip("9.9.9.9")
        );
    }

    #[test]
    fn ipv4_mapped_xff_entry_is_canonicalized() {
        let tp = TrustedProxies::default();
        let req = req_with_xff(Some("::ffff:9.9.9.9"));
        assert_eq!(
            tp.extract_client_ip(&req, Some(ip("10.0.0.1"))),
            ip("9.9.9.9")
        );
    }
}
