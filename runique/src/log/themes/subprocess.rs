//! Tracing of the process started beside the application (feature `subprocess`).
use tracing::Level;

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
