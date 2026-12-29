//! Tracing of the process started beside the application (feature `subprocess`).
#[cfg(feature = "subprocess")]
use runique_i18n::keys;
use tracing::Level;

#[cfg(feature = "subprocess")]
use crate::log::messages::messages;

#[cfg(feature = "subprocess")]
const TARGET: &str = "runique::log::subprocess";

/// Subprocess tracing.
///
/// A failure is never silent: left unset, `exit`, `restart`, `upstream` and
/// `refused` keep the level they always had (`WARN`). A process that can't be
/// started, is given up, or doesn't hold its port stays at `ERROR` whatever
/// is set here.
#[derive(Debug, Clone, Default)]
pub struct SubprocessTracing {
    /// The process was started, on which port. Off when unset.
    pub spawn: Option<Level>,
    /// The process stopped by itself, or had to be killed at shutdown.
    pub exit: Option<Level>,
    /// The process is started again after it stopped.
    pub restart: Option<Level>,
    /// The process can't be reached, or did not answer in time.
    pub upstream: Option<Level>,
    /// Requests refused before the process gets them (no CSRF header, body too
    /// large).
    pub refused: Option<Level>,
}

impl SubprocessTracing {
    /// Creates a config with every channel unset.
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets the level for process starts.
    #[must_use]
    pub fn spawn(mut self, level: Level) -> Self {
        self.spawn = Some(level);
        self
    }
    /// Sets the level for a process that stopped by itself or was killed at shutdown.
    #[must_use]
    pub fn exit(mut self, level: Level) -> Self {
        self.exit = Some(level);
        self
    }
    /// Sets the level for restarts.
    #[must_use]
    pub fn restart(mut self, level: Level) -> Self {
        self.restart = Some(level);
        self
    }
    /// Sets the level for a process that can't be reached or is too slow.
    #[must_use]
    pub fn upstream(mut self, level: Level) -> Self {
        self.upstream = Some(level);
        self
    }
    /// Sets the level for requests refused before the process gets them.
    #[must_use]
    pub fn refused(mut self, level: Level) -> Self {
        self.refused = Some(level);
        self
    }
    /// Turns process starts on at `Level::DEBUG`. The others already speak,
    /// louder than that.
    pub fn dev(self) -> Self {
        self.spawn(Level::DEBUG)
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
    fn headers_dropped(%path, %headers) [DEBUG] => keys::framework::subprocess::log::HEADERS_DROPPED;
    fn not_owned(%path) [ERROR] => keys::framework::subprocess::log::NOT_OWNED;
    fn unreachable(%path, %error) [subprocess.upstream or WARN] => keys::framework::subprocess::log::UNREACHABLE;
    fn timeout(%path) [subprocess.upstream or WARN] => keys::framework::subprocess::log::TIMEOUT;
    fn csrf_header_required(%path) [subprocess.refused or WARN] => keys::framework::subprocess::log::CSRF_HEADER_REQUIRED;
    fn body_too_large(%path) [subprocess.refused or WARN] => keys::framework::subprocess::log::BODY_TOO_LARGE;
}
