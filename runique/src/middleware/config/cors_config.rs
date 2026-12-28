//! CORS configuration passed via closure to the builder.
use axum::http::{HeaderValue, header::HOST, request::Parts};
use serde::{Deserialize, Serialize};

use crate::{
    config::server::domains::LinkedHosts, middleware::errors::error::redact_sensitive_path,
    translation::t,
};

/// CORS configuration passed via closure to `.with_cors(|c| { ... })`.
///
/// Disabled by default: configure origins explicitly.
/// Validation at build time: wildcard origin + `allow_credentials(true)` = BuildError.
///
/// # Example: separate frontend
/// ```rust,ignore
/// .middleware(|m| {
///     m.with_cors(|c| {
///         c.origin("https://app.mysite.com")
///          .allow_credentials(true)
///     })
/// })
/// ```
///
/// # Example: public API without a session
/// ```rust,ignore
/// m.with_cors(|c| c.any_origin())
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CorsConfig {
    pub(crate) origins: Vec<String>,
    pub(crate) allow_credentials: bool,
    pub(crate) max_age_secs: u64,
}

impl CorsConfig {
    /// Allows one specific origin (can be called several times).
    pub fn origin(mut self, origin: impl Into<String>) -> Self {
        self.origins.push(origin.into());
        self
    }

    /// Allows every origin (`*`). Incompatible with `allow_credentials(true)`.
    pub fn any_origin(mut self) -> Self {
        self.origins = vec!["*".to_string()];
        self
    }

    /// Allows cross-origin cookies and auth headers.
    /// Forbidden if `any_origin()` is configured: BuildError at startup.
    pub fn allow_credentials(mut self, allow: bool) -> Self {
        self.allow_credentials = allow;
        self
    }

    /// How long preflight responses are cached (seconds, default: 3600).
    pub fn max_age(mut self, secs: u64) -> Self {
        self.max_age_secs = secs;
        self
    }

    pub(crate) fn is_wildcard(&self) -> bool {
        self.origins.iter().any(|o| o == "*")
    }

    /// Says what is allowed, once at startup (`middleware.cors`).
    pub(crate) fn log_active(&self) {
        if let Some(level) = crate::log::log_level!(middleware.cors) {
            crate::runique_log!(
                level,
                origins = %self.origins.join(", "),
                credentials = self.allow_credentials,
                "{}", t(runique_i18n::keys::framework::middleware::log::CORS_ACTIVE)
            );
        }
    }

    /// The layer: the listed origins, and the `linked` hosts, which share the
    /// session and so may always send their cookies.
    pub(crate) fn layer(&self, linked: LinkedHosts) -> tower_http::cors::CorsLayer {
        use std::time::Duration;

        use tower_http::cors::{
            AllowCredentials, AllowHeaders, AllowMethods, AllowOrigin, Any, CorsLayer,
        };

        let max_age = Duration::from_secs(if self.max_age_secs > 0 {
            self.max_age_secs
        } else {
            3600
        });

        let any_origin = self.is_wildcard();
        if any_origin && linked.is_empty() {
            return CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any)
                .max_age(max_age);
        }
        let origins: Vec<HeaderValue> = self
            .origins
            .iter()
            .filter_map(|o| HeaderValue::from_str(o).ok())
            .collect();
        // With credentials, the CORS rules forbid the `*` wildcard (tower-http
        // refuses it at startup): the preflight's own method and headers are
        // echoed back instead, still for the listed origins only.
        let (methods, headers) = if self.allow_credentials || !linked.is_empty() {
            (
                AllowMethods::mirror_request(),
                AllowHeaders::mirror_request(),
            )
        } else {
            (AllowMethods::from(Any), AllowHeaders::from(Any))
        };
        // A listed origin gets what `allow_credentials` says, never more
        // because other hosts are linked.
        let credentials = if linked.is_empty() {
            AllowCredentials::from(self.allow_credentials)
        } else {
            let (linked, listed) = (
                linked.clone(),
                self.allow_credentials.then(|| origins.clone()),
            );
            AllowCredentials::predicate(move |origin, _| {
                is_linked(&linked, origin)
                    || listed
                        .as_ref()
                        .is_some_and(|origins| origins.contains(origin))
            })
        };
        CorsLayer::new()
            .allow_origin(AllowOrigin::predicate(move |origin, request| {
                let allowed = any_origin || origins.contains(origin) || is_linked(&linked, origin);
                if !allowed {
                    log_refused_origin(origin, request);
                }
                allowed
            }))
            .allow_methods(methods)
            .allow_headers(headers)
            .allow_credentials(credentials)
            .max_age(max_age)
    }
}

fn is_linked(linked: &LinkedHosts, origin: &HeaderValue) -> bool {
    origin
        .to_str()
        .is_ok_and(|origin| linked.contains_origin(origin))
}

/// Says which origin was refused (`middleware.cors`). The site's own forms
/// send an `Origin` too: they are no other site's request.
fn log_refused_origin(origin: &HeaderValue, request: &Parts) {
    let Some(level) = crate::log::log_level!(middleware.cors) else {
        return;
    };
    let own_host = request
        .headers
        .get(HOST)
        .and_then(|host| host.to_str().ok())
        .or_else(|| request.uri.authority().map(|authority| authority.as_str()));
    let asking_host = origin
        .to_str()
        .ok()
        .and_then(|origin| origin.split_once("://"))
        .map(|(_, host)| host);
    if own_host.is_some() && own_host == asking_host {
        return;
    }
    crate::runique_log!(
        level,
        origin = ?origin,
        method = %request.method,
        path = %redact_sensitive_path(request.uri.path()),
        "{}", t(runique_i18n::keys::framework::middleware::log::CORS_ORIGIN_REFUSED)
    );
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderValue, Request, request::Parts};
    use serial_test::serial;
    use tracing::Level;
    use tracing_test::traced_test;

    use super::{CorsConfig, log_refused_origin};
    use crate::{
        log::{RuniqueLog, log_init, reset_log_for_test},
        translation::t,
    };
    use runique_i18n::keys::framework::middleware::log::{CORS_ACTIVE, CORS_ORIGIN_REFUSED};

    fn request_to(host: &str) -> Parts {
        Request::builder()
            .uri("/reset/secret-token")
            .header("host", host)
            .body(())
            .unwrap()
            .into_parts()
            .0
    }

    fn log_cors() {
        reset_log_for_test();
        log_init(RuniqueLog::new().middleware(|m| m.cors(Level::INFO)));
    }

    #[traced_test]
    #[test]
    #[serial]
    fn a_refused_origin_is_said_without_the_secrets_of_the_path() {
        log_cors();
        let origin = HeaderValue::from_static("https://evil.example");
        log_refused_origin(&origin, &request_to("app.example"));
        reset_log_for_test();
        assert!(logs_contain(&t(CORS_ORIGIN_REFUSED)));
        assert!(logs_contain("https://evil.example"));
        assert!(!logs_contain("secret-token"));
    }

    #[traced_test]
    #[test]
    #[serial]
    fn the_site_s_own_forms_and_a_channel_left_off_say_nothing() {
        log_cors();
        let own = HeaderValue::from_static("https://app.example");
        log_refused_origin(&own, &request_to("app.example"));
        reset_log_for_test();
        let other = HeaderValue::from_static("https://evil.example");
        log_refused_origin(&other, &request_to("app.example"));
        CorsConfig::default()
            .origin("https://app.example")
            .log_active();
        assert!(!logs_contain(&t(CORS_ORIGIN_REFUSED)));
        assert!(!logs_contain(&t(CORS_ACTIVE)));
    }

    #[traced_test]
    #[test]
    #[serial]
    fn the_allowed_origins_are_said_at_startup() {
        log_cors();
        CorsConfig::default()
            .origin("https://a.example")
            .origin("https://b.example")
            .allow_credentials(true)
            .log_active();
        reset_log_for_test();
        assert!(logs_contain(&t(CORS_ACTIVE)));
        assert!(logs_contain("https://a.example, https://b.example"));
        assert!(logs_contain("credentials=true"));
    }
}
