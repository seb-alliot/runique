//! `Upstream`: the program a path prefix is forwarded to.
use std::{
    error::Error as StdError,
    fmt,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use axum::{body::Body, http::HeaderName};
use hyper_util::client::legacy::Client;
use rand::RngExt;
use tokio::process::Command;

use super::{
    HeaderRefused, acceptable_header,
    constants::{DEFAULT_SHUTDOWN_GRACE, DEFAULT_TIMEOUT},
    process::supervise,
    proxy::forward::{OwnedConnector, client},
};
use crate::translation::tf;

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

/// A process on this machine that a path prefix is forwarded to. Cheap to
/// clone: clones share the client, the secret and the spawned process.
#[derive(Clone)]
pub struct Upstream {
    addr: SocketAddr,
    pub(super) secret: Arc<str>,
    pub(super) timeout: Duration,
    shutdown_grace: Duration,
    /// The project's own headers a client may send.
    pub(super) accepted_headers: Arc<Vec<HeaderName>>,
    pub(super) websockets: bool,
    pub(super) client: Client<OwnedConnector, Body>,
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
    pub(super) fn target(&self) -> Option<SocketAddr> {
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
}

/// Stops every process together, each in order (see [`Upstream::shutdown`]).
pub(crate) async fn shutdown_all(upstreams: &[Upstream]) {
    futures_util::future::join_all(upstreams.iter().map(Upstream::shutdown)).await;
}

#[cfg(test)]
#[path = "tests/supervise_tests.rs"]
mod supervise_tests;
#[cfg(test)]
#[path = "tests/subprocess.rs"]
mod tests;
