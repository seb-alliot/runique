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
    let tp = TrustedProxies::default();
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
    let tp = TrustedProxies::default();
    let peer = ip("10.0.0.1");
    for xff in ["9.9.9.9, 203.0.113.7:4711", "9.9.9.9, unknown", "9.9.9.9,"] {
        let req = req_with_xff(Some(xff));
        assert_eq!(tp.extract_client_ip(&req, Some(peer)), peer, "{xff}");
    }
    // Left of the first untrusted address, nothing is read: garbage there changes nothing.
    let req = req_with_xff(Some("unknown, 203.0.113.7"));
    assert_eq!(tp.extract_client_ip(&req, Some(peer)), ip("203.0.113.7"));
}

// ── none(): the secure-by-default set (SEC2) ─────────────────────

#[test]
fn none_ignores_spoofed_xff() {
    // End-to-end: with nothing trusted a same-network peer can't spoof the
    // client IP. The forged X-Forwarded-For is ignored, the real peer wins.
    let tp = TrustedProxies::none();
    let req = req_with_xff(Some("1.2.3.4"));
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
