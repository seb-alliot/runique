//! `Host` header validation middleware: rejects requests to unauthorized hosts.
use axum::{
    body::Body,
    extract::State,
    http::{HeaderMap, Request, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{aliases::AEngine, config::server::domains::HostPolicy};

impl HostPolicy {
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
