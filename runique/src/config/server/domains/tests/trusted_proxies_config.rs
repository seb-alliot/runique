use super::TrustedProxiesConfig;

fn trusted(cfg: TrustedProxiesConfig, ip: &str) -> bool {
    cfg.build().0.is_trusted(&ip.parse().unwrap())
}

#[test]
fn a_zero_prefix_range_fails_the_build_and_a_real_one_does_not() {
    use crate::{app::staging::MiddlewareStaging, config::ServerConfig};
    let checked = |range: &str| {
        MiddlewareStaging::new(ServerConfig::default())
            .with_trusted_proxies(|t| t.proxy("203.0.113.5").cidr(range))
            .server()
            .validate()
    };
    for range in ["0.0.0.0/0", "::/0"] {
        assert!(checked(range).is_err(), "{range}");
    }
    assert!(checked("10.0.0.0/8").is_ok());
}

#[test]
fn default_trusts_nothing_and_private_networks_is_opt_in() {
    // Secure by default: the closure starts empty, not even loopback trusted.
    assert!(!trusted(TrustedProxiesConfig::default(), "127.0.0.1"));
    assert!(!trusted(TrustedProxiesConfig::default(), "10.0.0.5"));
    // `private_networks()` opts the ranges back in.
    assert!(trusted(
        TrustedProxiesConfig::default().private_networks(),
        "127.0.0.1"
    ));
    assert!(trusted(
        TrustedProxiesConfig::default().private_networks(),
        "192.168.1.1"
    ));
    assert!(!trusted(
        TrustedProxiesConfig::default().private_networks(),
        "8.8.8.8"
    ));
}

#[test]
fn none_trusts_nothing() {
    assert!(!trusted(
        TrustedProxiesConfig::default().none(),
        "127.0.0.1"
    ));
    assert!(!trusted(TrustedProxiesConfig::default().none(), "10.0.0.5"));
}

#[test]
fn proxy_adds_exact_ip() {
    let cfg = || TrustedProxiesConfig::default().none().proxy("203.0.113.5");
    assert!(trusted(cfg(), "203.0.113.5"));
    assert!(!trusted(cfg(), "203.0.113.6"));
}

#[test]
fn cidr_adds_range() {
    let cfg = || {
        TrustedProxiesConfig::default()
            .none()
            .cidr("203.0.113.0/24")
    };
    assert!(trusted(cfg(), "203.0.113.42"));
    assert!(!trusted(cfg(), "203.0.114.1"));
}

#[test]
fn a_value_that_names_no_proxy_is_left_out_and_kept_for_the_start() {
    let (trusted, refused) = TrustedProxiesConfig::default()
        .proxy("not-an-ip")
        .cidr("10.0.0.0/99")
        .cidr("10.0.0.0")
        .proxy("203.0.113.5")
        .build();
    assert_eq!(refused, ["not-an-ip", "10.0.0.0/99", "10.0.0.0"]);
    assert!(!trusted.is_trusted(&"10.0.0.0".parse().unwrap()));
    assert!(trusted.is_trusted(&"203.0.113.5".parse().unwrap()));
}

/// The table is written in the code: none of its lines may be lost.
#[test]
fn every_private_network_is_trusted() {
    for ip in [
        "127.9.9.9",
        "10.1.1.1",
        "172.31.0.1",
        "192.168.0.9",
        "::1",
        "fd00::1",
    ] {
        assert!(
            trusted(TrustedProxiesConfig::default().private_networks(), ip),
            "{ip}"
        );
    }
    assert!(!trusted(
        TrustedProxiesConfig::default().private_networks(),
        "172.32.0.1"
    ));
}
