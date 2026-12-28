//! Starts a program on this machine (a Node API, a Python service), watches it
//! and forwards a path prefix to it, with Runique keeping the security on its
//! side of the wire. An `Upstream` without `spawn` or `supervise` forwards to a
//! program started elsewhere.
//!
//! ```rust,ignore
//! use std::sync::LazyLock;
//! use runique::subprocess::Upstream;
//!
//! static API: LazyLock<Upstream> = LazyLock::new(|| {
//!     let mut node = runique::tokio::process::Command::new("node");
//!     node.arg("server/main.ts");
//!     Upstream::local(3001).spawn(node).expect("node")
//! });
//!
//! urlpatterns! {
//!     "/api/{*path}" => any(|req| API.forward(req)),
//! }
//! ```
//!
//! What the upstream gets, whatever the client sent:
//!
//! - **CSRF**: a write request (anything but GET/HEAD) reaches it only with an
//!   `X-CSRF-Token` the CSRF middleware has already checked. The form fallback
//!   Runique allows elsewhere is closed here: nothing on the other side would
//!   check a `csrf_token` field. Paths in `csrf_exempt` pass unchecked.
//! - **Identity**: every `X-Runique-*` header the client sent is dropped. For
//!   a signed-in user, `X-Runique-User-Id`, `X-Runique-Username` (percent-
//!   encoded) and `X-Runique-Rank` are added, read from `CurrentUser`.
//! - **Proof of origin**: `X-Runique-Subprocess-Secret` carries a secret drawn at
//!   start-up, given to a spawned process as `RUNIQUE_SUBPROCESS_SECRET`. Another
//!   program of the machine calling the port directly can't produce it, so
//!   can't pose as a user.
//! - **Cookies**: the session cookie never leaves Runique, and a `Set-Cookie`
//!   from the upstream that would overwrite it is dropped.
//! - **Headers**: hop-by-hop headers (and those `Connection` names) are dropped
//!   both ways. From the client, only the standard ones pass (`Accept`,
//!   `Authorization`, `Content-Type`…), and those the project declares with
//!   [`Upstream::accept_header`]; any other is dropped, its name logged at
//!   `DEBUG`. `X-Forwarded-For` is set to `ClientIp`.
//! - **WebSockets**: refused unless the project opens them with
//!   [`Upstream::websockets`].
//! - **Connection**: loopback only (checked when the `Upstream` is built), a
//!   timeout (504), a body limit (413, Runique's `whole_request_mb`), 502 when the
//!   upstream is down.

use std::{
    error::Error as StdError,
    fmt,
    future::Future,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    time::Duration,
};

use axum::{
    body::Body,
    http::{HeaderMap, HeaderName, HeaderValue, Request, StatusCode, Uri, Version, header},
    response::{IntoResponse, Response},
};
use http_body_util::{LengthLimitError, Limited};
use hyper_util::{
    client::legacy::{Client, connect::HttpConnector},
    rt::{TokioExecutor, TokioIo},
};
use rand::RngExt;
use tokio::{net::TcpStream, process::Command};
use tower::Service;
use tracing::Level;

use crate::{
    auth::{current_user::CurrentUser, permissions::rank::Rang},
    config::server::session::is_session_cookie,
    errors::too_large,
    forms::prisme::extractor::{csrf_required, is_csrf_exempt},
    middleware::security::trusted_proxies::ClientIp,
    security::csrf::{CsrfToken, note_token_handed_out},
    translation::{t, tf},
    utils::{aliases::AEngine, owned_connection},
};

#[cfg(not(any(target_os = "linux", windows)))]
compile_error!(
    "the `subprocess` feature runs on Linux and Windows only: before each connection it checks \
     that the socket listening on the upstream's port belongs to the process Runique started, \
     which this system's checks are not written for"
);

/// Header carrying the secret to the upstream.
pub const SECRET_HEADER: &str = "x-runique-subprocess-secret";
/// Id of the signed-in user (absent for a visitor).
pub const USER_ID_HEADER: &str = "x-runique-user-id";
/// Username of the signed-in user, percent-encoded (absent for a visitor).
pub const USERNAME_HEADER: &str = "x-runique-username";
/// Rank of the signed-in user: `lambda`, `admin`, `dirigeant` or `superuser`.
pub const RANK_HEADER: &str = "x-runique-rank";
/// Environment variable giving a spawned process the secret.
pub const SECRET_ENV: &str = "RUNIQUE_SUBPROCESS_SECRET";
/// Environment variable giving a spawned process the port to listen on.
pub const PORT_ENV: &str = "RUNIQUE_SUBPROCESS_PORT";

/// Prefix of the headers Runique writes for the upstream.
const RUNIQUE_PREFIX: &str = "x-runique-";
/// Prefixes of the headers [`Upstream::accept_header`] refuses: Runique's own,
/// and those a proxy writes about the request it received (`X-Forwarded-For`,
/// `X-Original-URL`…), the user it signed in (`Remote-User`,
/// `X-Auth-Request-Email`…) or the TLS connection (`X-SSL-Client-Verify`…).
const RESERVED_PREFIXES: [&str; 9] = [
    RUNIQUE_PREFIX,
    "x-forwarded",
    "x-original-",
    "x-envoy-",
    "remote-",
    "x-remote-",
    "x-auth-request-",
    "x-ssl-",
    "ssl-client-",
];
/// Body limit when no engine is reachable (never in a built app): 1 MB.
const FALLBACK_BODY_LIMIT: usize = 1024 * 1024;
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const DEFAULT_SHUTDOWN_GRACE: Duration = Duration::from_secs(5);

/// Headers that describe one connection, not the message: never forwarded.
const HOP_BY_HOP: [&str; 9] = [
    "connection",
    "keep-alive",
    "proxy-connection",
    "proxy-authenticate",
    "proxy-authorization",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
];

/// The others it refuses: a program that believes one would take the client for
/// another visitor, or read another request than the one Runique checked.
const RESERVED_HEADERS: [&str; 30] = [
    // The visitor's address.
    "forwarded",
    "forwarded-for",
    "client-ip",
    "x-client-ip",
    "x-real-ip",
    "x-cluster-client-ip",
    "x-originating-ip",
    "x-appengine-user-ip",
    "x-azure-clientip",
    "x-azure-socketip",
    "true-client-ip",
    "fastly-client-ip",
    "proxy-client-ip",
    "wl-proxy-client-ip",
    "cf-connecting-ip",
    "cf-connecting-ipv6",
    "cf-pseudo-ipv4",
    // The host or the scheme asked for.
    "x-host",
    "x-scheme",
    "x-url-scheme",
    "front-end-https",
    // The signed-in user.
    "x-authenticated-user",
    "x-webauth-user",
    "x-client-cert",
    // Another path or method than the request's: the CSRF check and the
    // routes judged the real ones.
    "x-rewrite-url",
    "x-http-method-override",
    "x-http-method",
    "x-method-override",
    // Read as the `HTTP_PROXY` variable by CGI programs ("httpoxy"): their
    // own requests would go through the client's proxy.
    "proxy",
    "x-proxyuser-ip",
];

/// The client's headers that reach the upstream without being declared: they
/// describe the message or the browser, never who sends it. Compared as
/// written: `content_type` is not one of them.
const STANDARD_HEADERS: [&str; 38] = [
    "accept",
    "accept-charset",
    "accept-encoding",
    "accept-language",
    "access-control-request-headers",
    "access-control-request-method",
    "authorization",
    "cache-control",
    "content-digest",
    "content-disposition",
    "content-encoding",
    "content-language",
    "content-length",
    "content-location",
    "content-range",
    "content-type",
    "cookie",
    "date",
    "dnt",
    "host",
    "if-match",
    "if-modified-since",
    "if-none-match",
    "if-range",
    "if-unmodified-since",
    "last-event-id",
    "origin",
    "pragma",
    "prefer",
    "priority",
    "range",
    "referer",
    "repr-digest",
    "save-data",
    "sec-gpc",
    "upgrade-insecure-requests",
    "user-agent",
    "x-csrf-token",
];
/// Families of standard headers: what the browser says of the request's
/// context and of itself.
const STANDARD_PREFIXES: [&str; 2] = ["sec-fetch-", "sec-ch-"];

/// A header [`Upstream::accept_header`] can't let through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderRefused {
    /// Not a header name.
    Invalid(String),
    /// Written by Runique or a proxy, or about one connection: a client's
    /// would be forged.
    Reserved(String),
}

impl fmt::Display for HeaderRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (key, name) = match self {
            Self::Invalid(name) => (
                runique_i18n::keys::framework::middleware::error::SUBPROCESS_HEADER_INVALID,
                name,
            ),
            Self::Reserved(name) => (
                runique_i18n::keys::framework::middleware::error::SUBPROCESS_HEADER_RESERVED,
                name,
            ),
        };
        f.write_str(&tf(key, &[name.escape_debug().to_string()]))
    }
}

impl StdError for HeaderRefused {}

/// The address given is not on this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotLoopback(pub SocketAddr);

impl fmt::Display for NotLoopback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&tf(
            runique_i18n::keys::framework::middleware::error::SUBPROCESS_NOT_LOOPBACK,
            &[self.0.to_string()],
        ))
    }
}

impl StdError for NotLoopback {}

/// The socket listening on the upstream's port belongs to a process Runique
/// did not start.
#[derive(Debug)]
struct NotOwned;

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
struct OwnedConnector {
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
async fn checked<E: Into<Box<dyn StdError + Send + Sync>>>(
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
fn client(owner: Option<Arc<supervise::State>>) -> Client<OwnedConnector, Body> {
    Client::builder(TokioExecutor::new()).build(OwnedConnector {
        http: HttpConnector::new(),
        owner,
    })
}

/// A process on this machine that a path prefix is forwarded to. Cheap to
/// clone: clones share the client, the secret and the spawned process.
#[derive(Clone)]
pub struct Upstream {
    addr: SocketAddr,
    secret: Arc<str>,
    timeout: Duration,
    shutdown_grace: Duration,
    /// The project's own headers a client may send.
    accepted_headers: Arc<Vec<HeaderName>>,
    websockets: bool,
    client: Client<OwnedConnector, Body>,
    /// The spawned process and the task watching it, stopped when the last
    /// clone is dropped.
    supervision: Option<Arc<supervise::Supervision>>,
}

impl fmt::Debug for Upstream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Never the secret.
        f.debug_struct("Upstream")
            .field("addr", &self.addr)
            .field("timeout", &self.timeout)
            .field("spawned", &self.supervision.is_some())
            .finish_non_exhaustive()
    }
}

impl Upstream {
    /// `127.0.0.1:port`.
    #[must_use]
    pub fn local(port: u16) -> Self {
        Self::build(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port))
    }

    /// Any loopback address (`127.0.0.0/8`, `::1`).
    ///
    /// # Errors
    /// [`NotLoopback`] for any other address: the identity headers and the
    /// secret travel in clear, they must not leave the machine.
    pub fn new(addr: SocketAddr) -> Result<Self, NotLoopback> {
        if addr.ip().is_loopback() {
            Ok(Self::build(addr))
        } else {
            Err(NotLoopback(addr))
        }
    }

    fn build(addr: SocketAddr) -> Self {
        let mut bytes = [0u8; 32];
        rand::rng().fill(&mut bytes);
        Self {
            addr,
            secret: Arc::from(hex::encode(bytes)),
            timeout: DEFAULT_TIMEOUT,
            shutdown_grace: DEFAULT_SHUTDOWN_GRACE,
            accepted_headers: Arc::default(),
            websockets: false,
            client: client(None),
            supervision: None,
        }
    }

    /// Longest wait for the upstream's response headers (30 s by default):
    /// past it, 504.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Time the process gets to quit once Runique stops (5 s by default):
    /// past it, killed. See [`shutdown`](Self::shutdown).
    #[must_use]
    pub fn shutdown_grace(mut self, grace: Duration) -> Self {
        self.shutdown_grace = grace;
        self
    }

    /// Lets one of the project's own headers (`X-Api-Version`…) through from the
    /// client; can be repeated. Its value is whatever the client wrote: never
    /// read who is asking from it, `X-Runique-User-Id` says that.
    ///
    /// # Errors
    /// [`HeaderRefused`] when `name` isn't a header name, or is one a client
    /// may never send (`X-Runique-*`, `X-Forwarded-*`, `Remote-User`…).
    pub fn accept_header(mut self, name: &str) -> Result<Self, HeaderRefused> {
        let name = acceptable_header(name)?;
        Arc::make_mut(&mut self.accepted_headers).push(name);
        Ok(self)
    }

    /// Lets WebSockets through. Neither CSRF nor CORS covers them: any site can
    /// open one with the visitor's cookies. The upstream must check their
    /// `Origin`, forwarded as it came, before it accepts them.
    #[must_use]
    pub fn websockets(mut self) -> Self {
        self.websockets = true;
        self
    }

    /// Stops the process in order: its stdin closed (the signal it waits for),
    /// then [`shutdown_grace`](Self::shutdown_grace) to finish its requests
    /// and quit, then killed. It is not started again; requests get 503.
    /// `RuniqueApp::run` calls it once the server has finished its own
    /// requests; call it yourself for an `Upstream` you mount by hand.
    pub async fn shutdown(&self) {
        if let Some(supervision) = &self.supervision {
            supervision.shutdown(self.shutdown_grace).await;
        }
    }

    /// The address requests are forwarded to.
    #[must_use]
    pub fn addr(&self) -> SocketAddr {
        self.target().unwrap_or(self.addr)
    }

    /// Where a request goes now: for a process Runique started, its port once
    /// it listens; `None` while it starts, between two starts, or once it
    /// gave up.
    fn target(&self) -> Option<SocketAddr> {
        match &self.supervision {
            None => Some(self.addr),
            Some(supervision) => supervision
                .listening()
                .map(|port| SocketAddr::new(self.addr.ip(), port)),
        }
    }

    /// The secret sent in [`SECRET_HEADER`], for an upstream not spawned by
    /// [`spawn`](Self::spawn) (pass it through its environment yourself).
    #[must_use]
    pub fn secret(&self) -> &str {
        &self.secret
    }

    /// Starts the upstream process with `command`, which gets:
    ///
    /// - [`SECRET_ENV`] and [`PORT_ENV`];
    /// - a piped stdin: it closes when Runique stops, however it stops, so the
    ///   process can exit on it (see the recipe in the docs);
    /// - of the inherited environment, only what the operating system needs
    ///   (`PATH`, locale, temporary directory): any other variable reaches it
    ///   only when `command` sets it.
    ///
    /// The process is killed when the last clone of this `Upstream` is dropped.
    /// It is not started again if it stops: Runique then answers 503 (see
    /// [`supervise`](Self::supervise) for restarts). Called from inside a
    /// Tokio runtime: a task watches the process.
    ///
    /// # Errors
    /// The process couldn't be started (program not found, ...).
    pub fn spawn(self, command: Command) -> std::io::Result<Self> {
        self.start(command, None, supervise::RestartPolicy::new(0))
    }

    /// Like [`spawn`](Self::spawn), and started again by `factory` when it
    /// stops: up to `max_restarts` times in a row (1 s, 2 s, 4 s… apart), the
    /// count starting again after 30 s of run. Past it, or for a process
    /// started by [`spawn`](Self::spawn) that stops, Runique answers 503.
    ///
    /// # Errors
    /// The first start failed (program not found, ...).
    pub fn supervise(
        self,
        factory: impl Fn() -> Command + Send + Sync + 'static,
        max_restarts: u32,
    ) -> std::io::Result<Self> {
        self.supervise_with(
            Arc::new(factory),
            supervise::RestartPolicy::new(max_restarts),
        )
    }

    pub(crate) fn supervise_with(
        self,
        factory: supervise::CommandFactory,
        policy: supervise::RestartPolicy,
    ) -> std::io::Result<Self> {
        let first = factory();
        self.start(first, Some(factory), policy)
    }

    fn start(
        mut self,
        first: Command,
        factory: Option<supervise::CommandFactory>,
        policy: supervise::RestartPolicy,
    ) -> std::io::Result<Self> {
        let supervision = supervise::start(first, factory, policy, self.secret.clone(), self.addr)?;
        self.client = client(Some(supervision.state()));
        self.supervision = Some(Arc::new(supervision));
        Ok(self)
    }

    /// The process gave up: every request gets a 503.
    #[must_use]
    pub fn is_down(&self) -> bool {
        self.supervision.as_ref().is_some_and(|s| s.is_down())
    }

    /// Waits until something listens on the upstream's address, for at most
    /// `limit`. `false` past it, or as soon as the process gave up.
    pub async fn wait_ready(&self, limit: Duration) -> bool {
        let Some(supervision) = &self.supervision else {
            return tokio::time::timeout(limit, supervise::until_listening(self.addr))
                .await
                .is_ok();
        };
        let deadline = tokio::time::Instant::now() + limit;
        loop {
            if supervision.is_down() {
                return false;
            }
            if supervision.listening().is_some() {
                return true;
            }
            if tokio::time::Instant::now() >= deadline {
                return false;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// Forwards `req` to the upstream. Meant as the handler of a catch-all
    /// route: `"/api/{*path}" => any(|req| API.forward(req))`.
    pub async fn forward(&self, req: Request<Body>) -> Response {
        let engine = req.extensions().get::<AEngine>().cloned();
        let (exempt, limit) = match &engine {
            Some(engine) => (
                is_csrf_exempt(req.uri().path(), &engine.config.server.csrf.exempt_paths),
                mb_to_bytes(engine.config.server.limits.whole_request_mb),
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

fn mb_to_bytes(mb: u64) -> usize {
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
fn caused_by<Cause: StdError + 'static>(error: &(dyn StdError + 'static)) -> bool {
    let mut source = Some(error);
    while let Some(current) = source {
        if current.is::<Cause>() {
            return true;
        }
        source = current.source();
    }
    false
}

/// Drops the headers named by `Connection`, then the hop-by-hop ones.
fn drop_hop_by_hop(headers: &mut HeaderMap) {
    let named: Vec<HeaderName> = headers
        .get_all(header::CONNECTION)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .filter_map(|name| HeaderName::from_bytes(name.trim().as_bytes()).ok())
        .collect();
    for name in named {
        headers.remove(name);
    }
    for name in HOP_BY_HOP {
        headers.remove(name);
    }
}

/// Keeps the standard headers and the `accepted` ones, without the session
/// cookie. Returns the names of the others, dropped.
fn sanitize_request_headers(headers: &mut HeaderMap, accepted: &[HeaderName]) -> Vec<String> {
    drop_hop_by_hop(headers);
    let dropped: Vec<HeaderName> = headers
        .keys()
        .filter(|name| !is_standard(name) && !accepted.contains(name))
        .cloned()
        .collect();
    for name in &dropped {
        headers.remove(name);
    }
    strip_session_cookie(headers);
    dropped.iter().map(ToString::to_string).collect()
}

/// See [`STANDARD_HEADERS`] and [`STANDARD_PREFIXES`].
fn is_standard(name: &HeaderName) -> bool {
    let name = name.as_str();
    STANDARD_HEADERS.contains(&name)
        || STANDARD_PREFIXES
            .iter()
            .any(|prefix| name.starts_with(prefix))
}

/// The header `name` a project declares, refused when it can't be let through.
pub(crate) fn acceptable_header(name: &str) -> Result<HeaderName, HeaderRefused> {
    let header = HeaderName::from_bytes(name.as_bytes())
        .map_err(|_| HeaderRefused::Invalid(name.to_string()))?;
    if is_reserved(&header) {
        return Err(HeaderRefused::Reserved(name.to_string()));
    }
    Ok(header)
}

/// A header no project may let through, see [`RESERVED_PREFIXES`],
/// [`RESERVED_HEADERS`] and [`HOP_BY_HOP`]. Also spelled with `_`, `.` or any other sign: some
/// servers (WSGI, CGI) read `x_runique_user_id` as `x-runique-user-id`.
fn is_reserved(name: &HeaderName) -> bool {
    let name = name
        .as_str()
        .replace(|c: char| !c.is_ascii_alphanumeric(), "-");
    RESERVED_PREFIXES
        .iter()
        .any(|prefix| name.starts_with(prefix))
        || RESERVED_HEADERS.contains(&name.as_str())
        || HOP_BY_HOP.contains(&name.as_str())
}

/// Keeps every cookie but the session's.
fn strip_session_cookie(headers: &mut HeaderMap) {
    let kept: Vec<String> = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .map(str::trim)
        .filter(|pair| !pair.is_empty() && !is_session_cookie(cookie_name(pair)))
        .map(str::to_string)
        .collect();
    headers.remove(header::COOKIE);
    if !kept.is_empty()
        && let Ok(value) = HeaderValue::from_str(&kept.join("; "))
    {
        headers.insert(header::COOKIE, value);
    }
}

fn cookie_name(pair: &str) -> &str {
    pair.split_once('=').map_or(pair, |(name, _)| name).trim()
}

/// The headers only Runique writes: who is asking, from where, and the proof
/// the request comes from Runique.
fn set_identity(
    headers: &mut HeaderMap,
    user: Option<&CurrentUser>,
    client_ip: Option<IpAddr>,
    secret: &str,
) {
    if let Ok(value) = HeaderValue::from_str(secret) {
        headers.insert(SECRET_HEADER, value);
    }
    if let Some(ip) = client_ip
        && let Ok(value) = HeaderValue::from_str(&ip.to_string())
    {
        headers.insert("x-forwarded-for", value);
    }
    let Some(user) = user else { return };
    if let Ok(value) = HeaderValue::from_str(&user.id.to_string()) {
        headers.insert(USER_ID_HEADER, value);
    }
    if let Ok(value) = HeaderValue::from_str(&urlencoding::encode(&user.username)) {
        headers.insert(USERNAME_HEADER, value);
    }
    headers.insert(RANK_HEADER, HeaderValue::from_static(rank_name(user.rang)));
}

fn rank_name(rang: Rang) -> &'static str {
    match rang {
        Rang::Lambda => "lambda",
        Rang::Admin => "admin",
        Rang::Dirigeant => "dirigeant",
        Rang::Superuser => "superuser",
    }
}

/// Hop-by-hop headers, any `Set-Cookie` that would replace the session's, and
/// what only Runique answers: CORS (its `CorsConfig` alone decides which
/// sites may read a response), the CSRF token, and the `X-Runique-*` headers,
/// which a program echoing its request would send back with the secret.
fn sanitize_response_headers(headers: &mut HeaderMap) {
    drop_hop_by_hop(headers);
    let runique_s: Vec<HeaderName> = headers
        .keys()
        .filter(|name| is_answered_by_runique(name))
        .cloned()
        .collect();
    for name in runique_s {
        headers.remove(name);
    }
    let kept: Vec<HeaderValue> = headers
        .get_all(header::SET_COOKIE)
        .iter()
        .filter(|value| {
            // Unreadable or nameless (`=id=x`, sent back by browsers as
            // `id=x`): dropped like the session cookie itself.
            value.to_str().is_ok_and(|cookie| {
                let name = cookie_name(cookie);
                !name.is_empty() && !is_session_cookie(name)
            })
        })
        .cloned()
        .collect();
    headers.remove(header::SET_COOKIE);
    for value in kept {
        headers.append(header::SET_COOKIE, value);
    }
}

/// A response header the upstream may not set.
fn is_answered_by_runique(name: &HeaderName) -> bool {
    let name = name.as_str();
    name.starts_with("access-control-")
        || name.starts_with(RUNIQUE_PREFIX)
        || name == "x-csrf-token"
}

pub(crate) mod supervise;
mod websocket;

/// Stops every process together, each in order (see [`Upstream::shutdown`]).
pub(crate) async fn shutdown_all(upstreams: &[Upstream]) {
    futures_util::future::join_all(upstreams.iter().map(Upstream::shutdown)).await;
}

#[cfg(test)]
mod supervise_tests;
#[cfg(test)]
mod tests;
