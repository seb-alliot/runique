use super::*;

fn tls(redirect_to_https: bool, automatic: bool) -> TlsConfig {
    TlsConfig {
        redirect_to_https,
        certificate: CertificateConfig {
            automatic,
            ..Default::default()
        },
        ..Default::default()
    }
}

/// HSTS gated on real HTTPS: no forced HTTPS lock-in over plain HTTP.
#[test]
fn hsts_only_over_real_https() {
    assert!(!tls(false, false).should_emit_hsts(), "plain HTTP");
    assert!(tls(true, false).should_emit_hsts(), "HTTPS is forced");
    assert!(tls(false, true).should_emit_hsts(), "Runique serves TLS");
}

#[test]
fn hsts_value_none_when_not_https() {
    assert_eq!(tls(false, false).hsts_header_value(), None);
}

#[test]
fn hsts_value_default_has_no_preload() {
    assert_eq!(
        tls(true, false).hsts_header_value().as_deref(),
        Some("max-age=31536000; includeSubDomains")
    );
}
