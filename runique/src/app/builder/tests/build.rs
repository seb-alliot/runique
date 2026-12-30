use runique_i18n::keys::framework::build::log::{
    DEBUG_IN_PROD, HSTS_PRELOAD_SET_BUT_COMBO_INVALID, PROXIES_REFUSED,
};
use tracing_test::traced_test;

use super::{warn_debug_in_prod, warn_hsts_preload, warn_refused_proxies};
use crate::{
    config::{RuniqueConfig, server::StrictTransportConfig},
    translation::t,
};

fn hsts(preload: bool, include_subdomains: bool, max_age: u64) -> RuniqueConfig {
    let mut config = RuniqueConfig::default();
    config.server.tls.strict_transport = StrictTransportConfig {
        max_age_seconds: max_age,
        include_subdomains,
        preload,
    };
    config
}

#[traced_test]
#[test]
fn a_preload_without_include_subdomains_is_warned() {
    warn_hsts_preload(&hsts(true, false, 31_536_000));
    assert!(logs_contain(&t(HSTS_PRELOAD_SET_BUT_COMBO_INVALID)));
    assert!(logs_contain("include_subdomains=false"));
}

#[traced_test]
#[test]
fn a_preload_under_a_year_is_warned() {
    warn_hsts_preload(&hsts(true, true, 31_535_999));
    assert!(logs_contain(&t(HSTS_PRELOAD_SET_BUT_COMBO_INVALID)));
    assert!(logs_contain("max_age=31535999"));
}

#[traced_test]
#[test]
fn a_valid_preload_is_not_warned() {
    warn_hsts_preload(&hsts(true, true, 31_536_000));
    assert!(!logs_contain(&t(HSTS_PRELOAD_SET_BUT_COMBO_INVALID)));
}

#[traced_test]
#[test]
fn a_bad_combo_without_preload_is_not_warned() {
    warn_hsts_preload(&hsts(false, false, 0));
    assert!(!logs_contain(&t(HSTS_PRELOAD_SET_BUT_COMBO_INVALID)));
}

fn mode(debug: bool, dev: bool) -> RuniqueConfig {
    RuniqueConfig {
        debug,
        dev,
        ..RuniqueConfig::default()
    }
}

#[traced_test]
#[test]
fn debug_in_production_is_warned() {
    warn_debug_in_prod(&mode(true, false));
    assert!(logs_contain(&t(DEBUG_IN_PROD)));
}

#[traced_test]
#[test]
fn debug_in_development_is_not_warned() {
    warn_debug_in_prod(&mode(true, true));
    assert!(!logs_contain(&t(DEBUG_IN_PROD)));
}

#[traced_test]
#[test]
fn production_without_debug_is_not_warned() {
    warn_debug_in_prod(&mode(false, false));
    assert!(!logs_contain(&t(DEBUG_IN_PROD)));
}

#[traced_test]
#[test]
fn development_without_debug_is_not_warned() {
    warn_debug_in_prod(&mode(false, true));
    assert!(!logs_contain(&t(DEBUG_IN_PROD)));
}

#[traced_test]
#[test]
#[serial_test::serial]
fn the_policy_in_force_is_said_when_its_channel_is_on() {
    use tracing::Level;

    use crate::log::{RuniqueLog, log_init, reset_log_for_test};
    let key = runique_i18n::keys::framework::middleware::log::CSP_ACTIVE;

    reset_log_for_test();
    super::log_csp(&crate::config::server::headers::SecurityPolicy::strict());
    assert!(!logs_contain(&t(key)), "the channel is off");

    log_init(RuniqueLog::new().middleware(|m| m.csp(Level::INFO)));
    super::log_csp(&crate::config::server::headers::SecurityPolicy::strict());
    reset_log_for_test();
    assert!(logs_contain(&t(key)));
    assert!(logs_contain("script-src 'self' 'nonce-…'"));
}

#[traced_test]
#[test]
#[serial_test::serial]
fn a_source_browsers_misread_is_said_with_every_channel_off() {
    use crate::{
        config::server::headers::SecurityPolicy, log::reset_log_for_test, translation::tf,
    };
    let said = |directive, source| {
        tf(
            runique_i18n::keys::framework::middleware::log::CSP_SOURCE_UNUSABLE,
            &[directive, source],
        )
    };
    reset_log_for_test();
    super::log_csp(&SecurityPolicy {
        img_src: vec!["self".into(), "data:".into()],
        ..SecurityPolicy::default()
    });
    assert!(logs_contain(&said("img-src", "self")));
    assert!(!logs_contain(&said("img-src", "data:")));
}

#[traced_test]
#[test]
fn a_proxy_that_names_no_address_is_warned() {
    warn_refused_proxies(&["10.0.0.0/99".to_string(), "nginx".to_string()]);
    assert!(logs_contain(&t(PROXIES_REFUSED)));
    assert!(logs_contain("10.0.0.0/99, nginx"));
}

#[traced_test]
#[test]
fn readable_proxies_are_not_warned() {
    warn_refused_proxies(&[]);
    assert!(!logs_contain(&t(PROXIES_REFUSED)));
}
