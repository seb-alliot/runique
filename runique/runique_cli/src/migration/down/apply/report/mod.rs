//! `migration down` 4.4: what the run came to, handed to the master, which
//! shows it.
use crate::migration::builder_rollback::snapshots::NamesBefore;

/// What a `migration down` came to.
#[derive(Debug, Default)]
pub(crate) struct DownReport {
    /// The migrations taken back, the most recent first: their files are
    /// gone.
    pub(crate) undone: Vec<String>,
    /// Those Runique didn't write: rolled back, their files kept.
    pub(crate) kept: Vec<String>,
    /// The names no `changed_from` could be written for.
    pub(crate) left_out: NamesBefore,
    /// The error of the migration crate: what is above was rolled back
    /// before it.
    pub(crate) failure: Option<anyhow::Error>,
}
