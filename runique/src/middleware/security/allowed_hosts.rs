//! `Host` header validation middleware: rejects requests to unauthorized hosts.
use axum::{
    body::Body,
    extract::State,
    http::{HeaderMap, Request, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

use crate::{translation::t, utils::aliases::AEngine};

/// Host validation policy: allowlist with wildcard support (`.domain.fr`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HostPolicy {
    /// List of allowed hosts (exact or wildcard prefixed by `.`).
    pub allowed_hosts: Vec<String>,
    /// Enables or disables validation. If `false`, all requests pass.
    pub enabled: bool,
}

/// `host` as it is compared: a host name is case-insensitive, `example.com.`
/// (the fully qualified form) names the same host as `example.com`, and the
/// port says nothing of the site.
pub(crate) fn normalize_host(host: &str) -> String {
    let bare = if host.starts_with('[') {
        // No `]` (e.g. `Host: [::1`): kept whole, it matches no entry.
        host.find(']').map_or(host, |end| &host[..=end])
    } else {
        host.split(':').next().unwrap_or(host)
    };
    bare.strip_suffix('.').unwrap_or(bare).to_ascii_lowercase()
}

impl HostPolicy {
    /// Creates a policy from an explicit allowlist and enabled flag.
    pub fn new(allowed_hosts: Vec<String>, enabled: bool) -> Self {
        Self {
            allowed_hosts,
            enabled,
        }
    }
    /// Checks `host` (its port and IPv6 brackets are stripped first) against
    /// the allowlist. An entry of `*` matches anything; an entry prefixed
    /// with `.` matches that suffix and any subdomain of it, but not
    /// look-alike domains (e.g. `.exemple.com` does not match
    /// `malicious-exemple.com`). Does not consult `enabled`: that gate is
    /// applied by the caller (see `HostPolicy::validate` and the middleware).
    #[must_use]
    pub fn is_host_allowed(&self, host: &str) -> bool {
        let host = normalize_host(host);

        self.allowed_hosts.iter().any(|allowed_raw| {
            let allowed = allowed_raw.trim();

            if allowed == "*" {
                return true;
            }

            // An empty host (`Host: .`, a stray comma in the list) matches nothing.
            if host.is_empty() {
                return false;
            }

            // normalization on allowed side too
            let allowed_host = normalize_host(allowed);

            if let Some(suffix) = allowed_host.strip_prefix('.') {
                host == suffix
                    || (host.ends_with(allowed_host.as_str())
                        && host.as_bytes()[host.len().saturating_sub(allowed_host.len())] == b'.')
            } else {
                allowed_host == host
            }
        })
    }

    /// Extracts the `Host` header and checks it via `is_host_allowed`,
    /// returning a `400 Bad Request` with a generic message on a missing or
    /// disallowed host.
    pub fn validate(&self, headers: &HeaderMap) -> Result<(), (StatusCode, String)> {
        let invalid = crate::translation::t(
            runique_i18n::keys::framework::middleware::label::INVALID_HOST_HEADER,
        );
        let host = match headers.get(header::HOST) {
            Some(h) => h.to_str().unwrap_or(&invalid),
            None => {
                return Err((
                    StatusCode::BAD_REQUEST,
                    self.make_error_message(&crate::translation::t(
                        runique_i18n::keys::framework::middleware::label::NO_HOST,
                    )),
                ));
            }
        };

        if !self.is_host_allowed(host) {
            return Err((StatusCode::BAD_REQUEST, self.make_error_message(host)));
        }
        Ok(())
    }

    pub(crate) fn make_error_message(&self, _host: &str) -> String {
        t(runique_i18n::keys::framework::middleware::error::BAD_REQUEST).into_owned()
    }
}

/// The page that sent the request belongs to a host sharing the session: noted
/// here, where hosts are known, and read by the CSRF check.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FromLinkedHost;

/// Refuses a request naming a host that isn't accepted, and notes the ones
/// coming from a linked host (`.share_session_between()`).
pub(crate) async fn allowed_hosts_middleware(
    State(engine): State<AEngine>,
    mut request: Request<Body>,
    next: Next,
) -> Response {
    if from_linked_host(&engine, &request) {
        request.extensions_mut().insert(FromLinkedHost);
    }

    if !engine.security.hosts.enabled {
        return next.run(request).await;
    }

    let host = requested_host(&request);

    let host = match host {
        Some(h) => h,
        None => {
            if let Some(level) = crate::log::log_level!(middleware.host_validation) {
                crate::runique_log!(
                    level,
                    "{}",
                    crate::translation::t(
                        runique_i18n::keys::framework::middleware::log::HOST_REJECTED_NO_HOST_HEADER_URI
                    )
                );
            }
            let msg = engine
                .security
                .hosts
                .make_error_message(&crate::translation::t(
                    runique_i18n::keys::framework::middleware::label::NO_HOST,
                ));
            return (StatusCode::BAD_REQUEST, msg).into_response();
        }
    };

    if !engine.security.hosts.is_host_allowed(host) {
        if let Some(level) = crate::log::log_level!(middleware.host_validation) {
            crate::runique_log!(level, host = %host, "{}", crate::translation::t(runique_i18n::keys::framework::middleware::log::HOST_REJECTED_NOT_ALLOWLIST));
        }
        let msg = engine.security.hosts.make_error_message(host);
        return (StatusCode::BAD_REQUEST, msg).into_response();
    }

    next.run(request).await
}

/// The host a request names. HTTP/2 uses the `:authority` pseudo-header
/// (exposed via `request.uri()`), not the `Host` header: read when `Host` is
/// absent.
fn requested_host(request: &Request<Body>) -> Option<&str> {
    request
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .or_else(|| request.uri().authority().map(|a| a.as_str()))
}

/// Both ends are linked: the page (`Origin`, which no page can write itself)
/// and the host it asks.
fn from_linked_host(engine: &AEngine, request: &Request<Body>) -> bool {
    let linked = &engine.security.linked_hosts;
    !linked.is_empty()
        && requested_host(request).is_some_and(|host| linked.contains(host))
        && request
            .headers()
            .get(header::ORIGIN)
            .and_then(|origin| origin.to_str().ok())
            .is_some_and(|origin| linked.contains_origin(origin))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exact_match() {
        let validator = HostPolicy::new(vec!["exemple.com".to_string()], true);

        assert!(validator.is_host_allowed("exemple.com"));
        assert!(!validator.is_host_allowed("www.exemple.com"));
        assert!(!validator.is_host_allowed("malicious.com"));
    }

    #[test]
    fn test_wildcard_subdomain() {
        let validator = HostPolicy::new(vec![".exemple.com".to_string()], true);
        assert!(validator.is_host_allowed("exemple.com"));
        assert!(validator.is_host_allowed("www.exemple.com"));
        assert!(validator.is_host_allowed("api.exemple.com"));
        assert!(validator.is_host_allowed("admin.api.exemple.com"));
        assert!(!validator.is_host_allowed("malicious.com"));
    }

    #[test]
    fn a_host_matches_whatever_its_case_or_trailing_dot() {
        let validator = HostPolicy::new(
            vec!["Exemple.com".to_string(), ".Api.exemple.com".to_string()],
            true,
        );
        for host in [
            "exemple.com",
            "EXEMPLE.COM",
            "exemple.com.",
            "Exemple.Com:8080",
        ] {
            assert!(validator.is_host_allowed(host), "{host}");
        }
        assert!(validator.is_host_allowed("V1.API.exemple.com."));
        for host in [
            "exemple.com..",
            "xexemple.com",
            "exemple.co",
            "evil-api.exemple.com",
        ] {
            assert!(!validator.is_host_allowed(host), "{host}");
        }
    }

    #[test]
    fn an_empty_host_matches_no_entry_even_an_empty_one() {
        let validator = HostPolicy::new(vec![String::new(), "exemple.com".to_string()], true);
        for host in ["", ".", ":8080"] {
            assert!(!validator.is_host_allowed(host), "{host:?}");
        }
        assert!(validator.is_host_allowed("exemple.com"));
    }

    #[test]
    fn test_wildcard_all() {
        let validator = HostPolicy::new(vec!["*".to_string()], true);

        assert!(validator.is_host_allowed("exemple.com"));
        assert!(validator.is_host_allowed("anything.com"));
    }

    #[test]
    fn test_multiple_hosts() {
        let validator = HostPolicy::new(
            vec![
                "exemple.com".to_string(),
                "www.exemple.com".to_string(),
                ".api.exemple.com".to_string(),
            ],
            true,
        );

        assert!(validator.is_host_allowed("exemple.com"));
        assert!(validator.is_host_allowed("www.exemple.com"));
        assert!(validator.is_host_allowed("api.exemple.com"));
        assert!(validator.is_host_allowed("v1.api.exemple.com"));
        assert!(!validator.is_host_allowed("other.exemple.com"));
    }

    #[test]
    fn test_host_with_port() {
        let validator = HostPolicy::new(vec!["exemple.com".to_string()], true);

        assert!(validator.is_host_allowed("exemple.com:8080"));
        assert!(validator.is_host_allowed("exemple.com:443"));
    }

    #[test]
    fn test_disabled_allows_all() {
        // Validation disabled via RUNIQUE_ENABLE_HOST_VALIDATION=false
        // Bypass happens at the middleware level, not in is_host_allowed
        let validator = HostPolicy::new(vec!["exemple.com".to_string()], false);
        assert!(!validator.is_host_allowed("anything.com"));
        assert!(!validator.is_host_allowed("malicious.com"));
    }

    #[test]
    fn test_wildcard_subdomain_security() {
        // Test to ensure "malicious-exemple.com" does not match ".exemple.com"
        let validator = HostPolicy::new(vec![".exemple.com".to_string()], true);

        // Should match
        assert!(validator.is_host_allowed("exemple.com"));
        assert!(validator.is_host_allowed("www.exemple.com"));
        assert!(validator.is_host_allowed("api.exemple.com"));

        // Should NOT match (security bug)
        assert!(!validator.is_host_allowed("malicious-exemple.com"));
        assert!(!validator.is_host_allowed("evil-exemple.com"));
        assert!(!validator.is_host_allowed("exemple.com.evil.com"));
    }
}
