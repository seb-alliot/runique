//! The headers that say the same thing in every response, prepared once.
use std::sync::OnceLock;

use axum::http::{
    HeaderMap, HeaderName, HeaderValue,
    header::{REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS},
};

use crate::config::server::{headers::PermissionsPolicy, tls::TlsConfig};

/// What every response carries: a page, an error page, a static file, a media.
pub(crate) fn common_headers() -> [(HeaderName, HeaderValue); 3] {
    [
        (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
        (X_FRAME_OPTIONS, HeaderValue::from_static("DENY")),
        (
            REFERRER_POLICY,
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ),
    ]
}

/// Writes [`common_headers`], in place of what the response had: `extend` on a
/// `HeaderMap` would add a second line beside the first.
pub(crate) fn set_common_headers(headers: &mut HeaderMap) {
    for (name, value) in common_headers() {
        headers.insert(name, value);
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    /// A proxied page may bring its own values: one line each, Runique's.
    #[test]
    fn the_common_headers_replace_those_of_the_response() {
        let mut headers = HeaderMap::new();
        headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("SAMEORIGIN"));
        headers.append(X_FRAME_OPTIONS, HeaderValue::from_static("ALLOWALL"));
        set_common_headers(&mut headers);
        for (name, value) in common_headers() {
            let sent: Vec<_> = headers.get_all(&name).iter().collect();
            assert_eq!(sent, [&value], "{name}");
        }
    }
}
