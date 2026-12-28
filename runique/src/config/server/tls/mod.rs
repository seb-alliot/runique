//! HTTPS: the redirect, the automatic certificate, HSTS.
mod certificate;
mod strict_transport;

pub use certificate::CertificateConfig;
use serde::{Deserialize, Serialize};
pub use strict_transport::StrictTransportConfig;

use crate::config::env::env_flag;

/// How the site is served over HTTPS.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TlsConfig {
    /// Redirects HTTP to HTTPS (env: `ENFORCE_HTTPS`, default: `false`).
    pub redirect_to_https: bool,
    /// The certificate Runique asks Let's Encrypt for.
    pub certificate: CertificateConfig,
    /// How long browsers must refuse plain HTTP (HSTS).
    pub strict_transport: StrictTransportConfig,
}

impl TlsConfig {
    /// Reads `ENFORCE_HTTPS`, the `ACME_*` and the `HSTS_*` variables.
    pub fn from_env() -> Self {
        Self {
            redirect_to_https: env_flag("ENFORCE_HTTPS", false),
            certificate: CertificateConfig::from_env(),
            strict_transport: StrictTransportConfig::from_env(),
        }
    }

    /// HSTS must be emitted ONLY if Runique actually serves HTTPS: TLS termination
    /// via ACME, or forced HTTPS redirection. Over plain HTTP the header would be
    /// ignored, and more importantly this avoids a year-long HTTPS lock-in
    /// (`max-age` + `includeSubDomains`/`preload`) on a deployment that isn't
    /// (yet) on HTTPS.
    #[must_use]
    pub fn should_emit_hsts(&self) -> bool {
        self.redirect_to_https || self.certificate.automatic
    }

    /// The `Strict-Transport-Security` header value to emit, or `None` when HSTS
    /// must not be sent (not over real HTTPS). Single source of truth used by
    /// every emission point (CSP middleware, error pages, static files) so they
    /// can't drift.
    #[must_use]
    pub fn hsts_header_value(&self) -> Option<String> {
        self.should_emit_hsts()
            .then(|| self.strict_transport.header_value())
    }
}

#[cfg(test)]
mod tests {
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
}
