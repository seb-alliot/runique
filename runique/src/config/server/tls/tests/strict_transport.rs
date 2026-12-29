use super::*;

#[test]
fn the_header_says_the_settings() {
    let hsts = StrictTransportConfig {
        max_age_seconds: 15_552_000,
        include_subdomains: false,
        preload: true,
    };
    assert_eq!(hsts.header_value(), "max-age=15552000; preload");
}

#[test]
fn preload_misconfig_detected() {
    let hsts = |include_subdomains, max_age_seconds| StrictTransportConfig {
        max_age_seconds,
        include_subdomains,
        preload: true,
    };
    assert!(hsts(false, ONE_YEAR_SECONDS).preload_misconfigured());
    assert!(!hsts(true, ONE_YEAR_SECONDS).preload_misconfigured());
    assert!(hsts(true, ONE_YEAR_SECONDS - 1).preload_misconfigured());
    assert!(!hsts(true, 2 * ONE_YEAR_SECONDS).preload_misconfigured());
}
