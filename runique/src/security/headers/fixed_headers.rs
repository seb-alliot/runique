//! The headers that say the same thing in every response, prepared once.
use std::sync::OnceLock;

use axum::http::HeaderValue;

use crate::config::server::{headers::PermissionsPolicy, tls::TlsConfig};

/// Filled by the first response from the engine's configuration, which
/// doesn't change afterwards. `None` inside: nothing to send.
#[derive(Debug, Default)]
pub struct FixedHeaders {
    permissions: OnceLock<Option<HeaderValue>>,
    strict_transport: OnceLock<Option<HeaderValue>>,
}

impl FixedHeaders {
    /// `Permissions-Policy`, as `policy` writes it.
    pub(crate) fn permissions(&self, policy: &PermissionsPolicy) -> Option<HeaderValue> {
        self.permissions
            .get_or_init(|| HeaderValue::from_str(&policy.to_header_value()).ok())
            .clone()
    }

    /// `Strict-Transport-Security`, when `tls` says the site is over HTTPS.
    pub(crate) fn strict_transport(&self, tls: &TlsConfig) -> Option<HeaderValue> {
        self.strict_transport
            .get_or_init(|| HeaderValue::from_str(&tls.hsts_header_value()?).ok())
            .clone()
    }
}
