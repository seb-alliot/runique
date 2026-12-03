//! Keys of `cli.migrate`.
pub mod error {
    pub const CARGO_MISSING: &str = "cli.migrate.error.cargo_missing";
    pub const CHANGED_FROM_KEPT: &str = "cli.migrate.error.changed_from_kept";
    pub const CRATE_MISSING: &str = "cli.migrate.error.crate_missing";
    pub const ENGINE_DEFAULTED: &str = "cli.migrate.error.engine_defaulted";
    pub const ENGINE_UNSUPPORTED: &str = "cli.migrate.error.engine_unsupported";
    pub const FAILED: &str = "cli.migrate.error.failed";
    pub const SQLITE_KEY_CHANGE: &str = "cli.migrate.error.sqlite_key_change";
}
pub mod info {
    pub const APPLIED_BEFORE_FAILURE: &str = "cli.migrate.info.applied_before_failure";
    pub const COMPLETE_DOWN: &str = "cli.migrate.info.complete_down";
    pub const COMPLETE_UP: &str = "cli.migrate.info.complete_up";
    pub const CRATE_CREATED: &str = "cli.migrate.info.crate_created";
    pub const FINISHED: &str = "cli.migrate.info.finished";
    pub const RUNNING: &str = "cli.migrate.info.running";
    pub const SNAPSHOTS_UPGRADED: &str = "cli.migrate.info.snapshots_upgraded";
}
