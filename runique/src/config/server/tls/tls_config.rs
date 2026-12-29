//! `TlsConfig`: HTTPS, its certificate and `Strict-Transport-Security`.
use serde::{Deserialize, Serialize};

use super::{CertificateConfig, StrictTransportConfig};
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
#[path = "tests/tls_config.rs"]
mod tests;
