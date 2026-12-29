//! `Host` header validation middleware: rejects requests to unauthorized hosts.
use axum::{
    body::Body,
    extract::State,
    http::{HeaderMap, Request, StatusCode, Uri, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{aliases::AEngine, config::server::domains::HostPolicy, translation::t};

impl HostPolicy {
    /// Checks the host a request names, in its `Host` header or, for HTTP/2,
    /// in its `uri`: the rule of the middleware. A missing or refused host is
    /// logged and answered by a `400 Bad Request` that names neither. Does not
    /// read `enabled`: the caller does.
    pub fn validate(&self, headers: &HeaderMap, uri: &Uri) -> Result<(), (StatusCode, String)> {
        let host = requested_host(headers, uri);
        if host.is_some_and(|host| self.is_host_allowed(host)) {
            return Ok(());
        }

        match host {
            Some(host) => crate::log::middleware::host_not_allowed(host),
            None => crate::log::middleware::host_missing(),
        }
        Err((
            StatusCode::BAD_REQUEST,
            t(runique_i18n::keys::framework::middleware::error::BAD_REQUEST).into_owned(),
        ))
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

    let hosts = &engine.security.hosts;
    if hosts.enabled
        && let Err(refused) = hosts.validate(request.headers(), request.uri())
    {
        return refused.into_response();
    }

    next.run(request).await
}

/// The host a request names. HTTP/2 uses the `:authority` pseudo-header
/// (exposed via the URI), not the `Host` header: read when `Host` is
/// absent.
fn requested_host<'r>(headers: &'r HeaderMap, uri: &'r Uri) -> Option<&'r str> {
    headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .or_else(|| uri.authority().map(|a| a.as_str()))
}

/// Both ends are linked: the page (`Origin`, which no page can write itself)
/// and the host it asks.
fn from_linked_host(engine: &AEngine, request: &Request<Body>) -> bool {
    let linked = &engine.security.linked_hosts;
    !linked.is_empty()
        && requested_host(request.headers(), request.uri())
            .is_some_and(|host| linked.contains(host))
        && request
            .headers()
            .get(header::ORIGIN)
            .and_then(|origin| origin.to_str().ok())
            .is_some_and(|origin| linked.contains_origin(origin))
}
