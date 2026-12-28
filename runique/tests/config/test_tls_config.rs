// Tests pour TlsConfig

use runique::config::server::TlsConfig;
use serial_test::serial;

use crate::utils::env::{del_env, set_env};

// ── Valeurs par défaut (sans variables d'environnement) ────────────────────────

#[test]
#[serial]
fn test_tls_config_defaults_enforce_https() {
    del_env("ENFORCE_HTTPS");
    let config = TlsConfig::from_env();
    assert!(
        !config.redirect_to_https,
        "redirect_to_https doit être false par défaut"
    );
}

// ── Lecture depuis variables d'environnement ───────────────────────────────────

#[test]
#[serial]
fn test_tls_config_enforce_https_true() {
    set_env("ENFORCE_HTTPS", "true");
    let config = TlsConfig::from_env();
    assert!(config.redirect_to_https);
    del_env("ENFORCE_HTTPS");
}

// Regression: `str::parse::<bool>()` only took `true`, so `True` fell back to
// the default `false` and HTTPS wasn't enforced, without a word.
#[test]
#[serial]
fn test_tls_config_enforce_https_whatever_the_case() {
    for value in ["True", "TRUE", "1", "yes", "On"] {
        set_env("ENFORCE_HTTPS", value);
        assert!(
            TlsConfig::from_env().redirect_to_https,
            "ENFORCE_HTTPS={value} must enforce HTTPS"
        );
    }
    del_env("ENFORCE_HTTPS");
}

// ── Default ───────────────────────────────────────────────────────────────────

#[test]
fn test_tls_config_default_trait() {
    let config = TlsConfig::default();
    assert!(!config.redirect_to_https);
    assert!(!config.certificate.automatic);
}

// Empty ACME values mean "not set" — from cargo-mutants survivors (2026-10-02).
#[test]
#[serial]
fn test_tls_config_empty_acme_values_are_not_set() {
    set_env("ACME_DOMAIN", "");
    set_env("ACME_EMAIL", "");
    set_env("ACME_CERTS_DIR", "");
    let config = TlsConfig::from_env();
    assert_eq!(config.certificate.domain, None);
    assert_eq!(config.certificate.contact_email, None);
    assert_eq!(config.certificate.folder, "./certs");

    set_env("ACME_DOMAIN", "example.com");
    set_env("ACME_EMAIL", "ops@example.com");
    set_env("ACME_CERTS_DIR", "/etc/certs");
    let config = TlsConfig::from_env();
    assert_eq!(config.certificate.domain.as_deref(), Some("example.com"));
    assert_eq!(
        config.certificate.contact_email.as_deref(),
        Some("ops@example.com")
    );
    assert_eq!(config.certificate.folder, "/etc/certs");
    del_env("ACME_DOMAIN");
    del_env("ACME_EMAIL");
    del_env("ACME_CERTS_DIR");
}
