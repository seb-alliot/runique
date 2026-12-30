//! Tracing of the process started beside the application (feature `subprocess`).
#[cfg(feature = "subprocess")]
use runique_i18n::keys;

use super::channels::channels;
#[cfg(feature = "subprocess")]
use crate::log::messages::messages;

#[cfg(feature = "subprocess")]
const TARGET: &str = "runique::log::subprocess";

channels! {
    /// Subprocess tracing.
    ///
    /// A failure is never silent: left unset, `exit`, `restart`, `upstream` and
    /// `refused` keep the level they always had (`WARN`). A process that can't be
    /// started, is given up, or doesn't hold its port stays at `ERROR` whatever
    /// is set here.
    SubprocessTracing {
        /// The process was started, on which port. Off when unset.
        spawn: Useful,
        /// The process stopped by itself, or had to be killed at shutdown.
        exit: AlwaysOn,
        /// The process is started again after it stopped.
        restart: AlwaysOn,
        /// The process can't be reached, or did not answer in time.
        upstream: AlwaysOn,
        /// Requests refused before the process gets them (no CSRF header, body too
        /// large).
        refused: AlwaysOn,
        /// The headers of a request the process does not get, by name. Off when
        /// unset.
        headers: Chatty,
    }
}

#[cfg(feature = "subprocess")]
messages! {
    fn spawn_failed(%error) [ERROR] => keys::framework::subprocess::log::SPAWN_FAILED;
    fn killed_at_stop(port, {delay}) [subprocess.exit or WARN] => keys::framework::subprocess::log::KILLED_AT_STOP;
    fn started(port, pid) [subprocess.spawn] => keys::framework::subprocess::log::STARTED;
    fn exited(port, %status) [subprocess.exit or WARN] => keys::framework::subprocess::log::EXITED;
    fn gave_up(port, restarts) [ERROR] => keys::framework::subprocess::log::GAVE_UP;
    fn restarting(port, {attempt}, {max_attempts}, {delay}) [subprocess.restart or WARN] => keys::framework::subprocess::log::RESTARTING;
    fn headers_dropped(%path, %headers) [subprocess.headers] => keys::framework::subprocess::log::HEADERS_DROPPED;
    fn not_owned(%path) [ERROR] => keys::framework::subprocess::log::NOT_OWNED;
    fn unreachable(%path, %error) [subprocess.upstream or WARN] => keys::framework::subprocess::log::UNREACHABLE;
    fn timeout(%path) [subprocess.upstream or WARN] => keys::framework::subprocess::log::TIMEOUT;
    fn csrf_header_required(%path) [subprocess.refused or WARN] => keys::framework::subprocess::log::CSRF_HEADER_REQUIRED;
    fn body_too_large(%path) [subprocess.refused or WARN] => keys::framework::subprocess::log::BODY_TOO_LARGE;
}
