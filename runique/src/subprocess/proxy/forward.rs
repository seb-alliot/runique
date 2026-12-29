//! A request forwarded to the upstream, and its answer.
use std::{
    error::Error as StdError,
    fmt,
    future::Future,
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
};

use axum::{
    body::Body,
    http::{HeaderMap, HeaderName, Request, StatusCode, Uri, Version, header},
    response::{IntoResponse, Response},
};
use http_body_util::{LengthLimitError, Limited};
use hyper_util::{
    client::legacy::{Client, connect::HttpConnector},
    rt::{TokioExecutor, TokioIo},
};
use tokio::net::TcpStream;
use tower::Service;
use tracing::Level;

use super::{
    headers::{RUNIQUE_PREFIX, sanitize_request_headers, sanitize_response_headers, set_identity},
    websocket,
};
use crate::subprocess::{
    Upstream,
    constants::FALLBACK_BODY_LIMIT,
    process::{owned_port::owned_connection, supervise},
};
use crate::{
    aliases::AEngine,
    auth::user::current_user::CurrentUser,
    errors::too_large,
    security::{
        csrf::{CsrfToken, csrf_required, is_csrf_exempt, note_token_handed_out},
        hosts::trusted_proxies::ClientIp,
    },
    translation::t,
};

/// The socket listening on the upstream's port belongs to a process Runique
/// did not start.
#[derive(Debug)]
pub(in crate::subprocess) struct NotOwned;

impl fmt::Display for NotOwned {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&t(
            runique_i18n::keys::framework::middleware::log::SUBPROCESS_NOT_OWNED,
        ))
    }
}

impl StdError for NotOwned {}

/// Opens the connections to the upstream. For a process Runique started,
/// each new connection goes through only once it is checked to reach that
/// process or one of its descendants: another program that took the port
/// gets the connection closed before a byte, never a request nor the secret.
#[derive(Clone)]
pub(in crate::subprocess) struct OwnedConnector {
    http: HttpConnector,
    owner: Option<Arc<supervise::State>>,
}

impl Service<Uri> for OwnedConnector {
    type Response = TokioIo<TcpStream>;
    type Error = Box<dyn StdError + Send + Sync>;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.http.poll_ready(cx).map_err(Into::into)
    }

    fn call(&mut self, uri: Uri) -> Self::Future {
        Box::pin(checked(self.http.call(uri), self.owner.clone()))
    }
}

/// The connection `connecting` opens, handed over only once it is checked
/// to reach the process of `owner`. The start running before the connection
/// must still be the one running after the check: a process that stopped,
/// or a new one on the same port, gets nothing opened for the one before.
pub(in crate::subprocess) async fn checked<E: Into<Box<dyn StdError + Send + Sync>>>(
    connecting: impl Future<Output = Result<TokioIo<TcpStream>, E>>,
    owner: Option<Arc<supervise::State>>,
) -> Result<TokioIo<TcpStream>, Box<dyn StdError + Send + Sync>> {
    let Some(state) = owner else {
        return connecting.await.map_err(Into::into);
    };
    let Some(before) = state.current() else {
        return Err(Box::new(NotOwned));
    };
    let stream = connecting.await.map_err(Into::into)?;
    let (local, peer) = (stream.inner().local_addr()?, stream.inner().peer_addr()?);
    let owned = peer.port() == before.port
        && tokio::task::spawn_blocking(move || owned_connection(before.pid, local, peer))
            .await
            .unwrap_or(false)
        && state.current() == Some(before);
    if owned {
        Ok(stream)
    } else {
        Err(Box::new(NotOwned))
    }
}

/// The client of an upstream; `owner` is the state of the process Runique
/// started, whose ownership of the port each connection checks.
pub(in crate::subprocess) fn client(
    owner: Option<Arc<supervise::State>>,
) -> Client<OwnedConnector, Body> {
    Client::builder(TokioExecutor::new()).build(OwnedConnector {
        http: HttpConnector::new(),
        owner,
    })
}

impl Upstream {
    /// Forwards `req` to the upstream. Meant as the handler of a catch-all
    /// route: `"/api/{*path}" => any(|req| API.forward(req))`.
    pub async fn forward(&self, req: Request<Body>) -> Response {
        let engine = req.extensions().get::<AEngine>().cloned();
        let (exempt, limit) = match &engine {
            Some(engine) => (
                is_csrf_exempt(req.uri().path(), &engine.config.server.csrf.exempt_paths),
                mb_to_bytes(engine.config.server.request_size.whole_request_mb),
            ),
            None => (false, FALLBACK_BODY_LIMIT),
        };
        self.forward_with(req, exempt, limit).await
    }

    /// [`forward`](Self::forward) with the exemption and the limit resolved.
    pub(crate) async fn forward_with(
        &self,
        mut req: Request<Body>,
        csrf_exempt: bool,
        body_limit: usize,
    ) -> Response {
        let Some(addr) = self.target() else {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        };
        if let Some(refusal) = csrf_refusal(&req, csrf_exempt) {
            return refusal;
        }
        if declared_length(req.headers()).is_some_and(|len| len > body_limit) {
            return body_too_large(req.uri().path());
        }
        let path = req.uri().path().to_string();

        let target = req.uri().path_and_query().map_or("/", |p| p.as_str());
        let Ok(uri) = format!("http://{addr}{target}").parse::<Uri>() else {
            return StatusCode::BAD_REQUEST.into_response();
        };

        let user = req.extensions().get::<CurrentUser>().cloned();
        let client_ip = req.extensions().get::<ClientIp>().map(|ip| ip.0);
        let websocket = self
            .websockets
            .then(|| websocket::Opening::asked_by(&mut req))
            .flatten();
        let dropped = sanitize_request_headers(req.headers_mut(), &self.accepted_headers);
        if !dropped.is_empty() {
            crate::runique_log!(
                Level::DEBUG,
                path = %path,
                headers = %dropped.join(", "),
                "{}", t(runique_i18n::keys::framework::middleware::log::SUBPROCESS_HEADERS_DROPPED)
            );
        }
        set_identity(req.headers_mut(), user.as_ref(), client_ip, &self.secret);
        if let Some(websocket) = &websocket {
            websocket.ask(req.headers_mut());
        }

        *req.uri_mut() = uri;
        *req.version_mut() = Version::HTTP_11;
        let req = req.map(|body| Body::new(Limited::new(body, body_limit)));

        match tokio::time::timeout(self.timeout, self.client.request(req)).await {
            Ok(Ok(mut response)) => {
                let accepted = websocket
                    .filter(|_| response.status() == StatusCode::SWITCHING_PROTOCOLS)
                    .map(|websocket| (websocket, hyper::upgrade::on(&mut response)));
                let mut response = response.map(Body::new);
                sanitize_response_headers(response.headers_mut());
                // A page of the upstream can't carry the token itself: its
                // scripts read it from the `X-CSRF-Token` header of their
                // next answers, which only a session gives. Serving the page
                // opens that session; an API answer or a file opens none.
                if !csrf_exempt && is_page(&response) {
                    note_token_handed_out();
                }
                if let Some((websocket, upstream)) = accepted {
                    websocket.join(upstream, response.headers_mut());
                }
                response
            }
            Ok(Err(error)) if caused_by::<LengthLimitError>(&error) => body_too_large(&path),
            Ok(Err(error)) if caused_by::<NotOwned>(&error) => {
                crate::runique_log!(
                    Level::ERROR,
                    path = %path,
                    "{}", t(runique_i18n::keys::framework::middleware::log::SUBPROCESS_NOT_OWNED)
                );
                StatusCode::BAD_GATEWAY.into_response()
            }
            Ok(Err(error)) => {
                crate::runique_log!(
                    crate::log::log_level!(subprocess.upstream).unwrap_or(Level::WARN),
                    path = %path,
                    error = %error,
                    "{}", t(runique_i18n::keys::framework::middleware::log::SUBPROCESS_UNREACHABLE)
                );
                StatusCode::BAD_GATEWAY.into_response()
            }
            Err(_) => {
                crate::runique_log!(
                    crate::log::log_level!(subprocess.upstream).unwrap_or(Level::WARN),
                    path = %path,
                    "{}", t(runique_i18n::keys::framework::middleware::log::SUBPROCESS_TIMEOUT)
                );
                StatusCode::GATEWAY_TIMEOUT.into_response()
            }
        }
    }
}

/// Whether the upstream answered with a page: a success whose content is HTML.
fn is_page(response: &Response) -> bool {
    response.status().is_success()
        && response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|content_type| {
                content_type
                    .trim_start()
                    .to_ascii_lowercase()
                    .starts_with("text/html")
            })
}

/// A write request about to be forwarded with no checked `X-CSRF-Token`.
///
/// The CSRF middleware has already refused a wrong header; what it lets
/// through without one is a form, whose `csrf_token` field nothing behind
/// Runique would check. A request the middleware never saw (no `CsrfToken`
/// extension: middleware off) is refused too, failing closed.
fn csrf_refusal(req: &Request<Body>, exempt: bool) -> Option<Response> {
    if exempt || !csrf_required(req.method()) {
        return None;
    }
    let checked =
        req.extensions().get::<CsrfToken>().is_some() && req.headers().contains_key("x-csrf-token");
    if checked {
        return None;
    }
    crate::runique_log!(
        crate::log::log_level!(subprocess.refused).unwrap_or(Level::WARN),
        path = %req.uri().path(),
        "{}", t(runique_i18n::keys::framework::middleware::log::SUBPROCESS_CSRF_HEADER_REQUIRED)
    );
    Some(
        (
            StatusCode::FORBIDDEN,
            t(runique_i18n::keys::framework::csrf::error::REQUIRED),
        )
            .into_response(),
    )
}

fn body_too_large(path: &str) -> Response {
    crate::runique_log!(
        crate::log::log_level!(subprocess.refused).unwrap_or(Level::WARN),
        path = %path,
        "{}", t(runique_i18n::keys::framework::middleware::log::SUBPROCESS_BODY_TOO_LARGE)
    );
    too_large(t(runique_i18n::keys::framework::forms::error::BODY_TOO_LARGE).to_string())
}

pub(in crate::subprocess) fn mb_to_bytes(mb: u64) -> usize {
    usize::try_from(mb.saturating_mul(1024 * 1024)).unwrap_or(usize::MAX)
}

fn declared_length(headers: &HeaderMap) -> Option<usize> {
    headers
        .get(header::CONTENT_LENGTH)?
        .to_str()
        .ok()?
        .parse()
        .ok()
}

/// Whether `Cause` is in the chain of the client error.
pub(in crate::subprocess) fn caused_by<Cause: StdError + 'static>(
    error: &(dyn StdError + 'static),
) -> bool {
    let mut source = Some(error);
    while let Some(current) = source {
        if current.is::<Cause>() {
            return true;
        }
        source = current.source();
    }
    false
}

/// A response header the upstream may not set.
pub(in crate::subprocess) fn is_answered_by_runique(name: &HeaderName) -> bool {
    let name = name.as_str();
    name.starts_with("access-control-")
        || name.starts_with(RUNIQUE_PREFIX)
        || name == "x-csrf-token"
}
