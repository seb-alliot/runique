use super::*;

fn ip(s: &str) -> IpAddr {
    s.parse().unwrap()
}

#[test]
fn none_trusts_no_address_at_all() {
    // The default when the app declares no proxy: not even a private range
    // or loopback is trusted, so a forwarded header is never believed.
    let tp = TrustedProxies::none();
    assert!(!tp.is_trusted(&ip("10.0.0.1")), "private range not trusted");
    assert!(!tp.is_trusted(&ip("127.0.0.1")), "loopback not trusted");
}
