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
mod constants;
mod upstream;
pub use constants::{PORT_ENV, SECRET_ENV};
pub(crate) use upstream::shutdown_all;
pub use upstream::{NotLoopback, Upstream};

pub(crate) use proxy::headers::acceptable_header;
pub use proxy::headers::{
    HeaderRefused, RANK_HEADER, SECRET_HEADER, USER_ID_HEADER, USERNAME_HEADER,
};

#[cfg(not(any(target_os = "linux", windows)))]
compile_error!(
    "the `subprocess` feature runs on Linux and Windows only: before each connection it checks \
     that the socket listening on the upstream's port belongs to the process Runique started, \
     which this system's checks are not written for"
);

pub(crate) mod process;
mod proxy;
pub mod staging;

pub(crate) use process::free_port;
pub use staging::SubProcessStaging;
