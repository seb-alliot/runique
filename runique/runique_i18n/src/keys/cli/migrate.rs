//! Keys of `cli.migrate`.
pub mod error {
    pub const CARGO_MISSING: &str = "cli.migrate.error.cargo_missing";
    pub const CRATE_MISSING: &str = "cli.migrate.error.crate_missing";
    pub const ENGINE_DEFAULTED: &str = "cli.migrate.error.engine_defaulted";
    pub const ENGINE_UNSUPPORTED: &str = "cli.migrate.error.engine_unsupported";
    pub const FAILED: &str = "cli.migrate.error.failed";
    pub const INTERRUPTED: &str = "cli.migrate.error.interrupted";
    pub const RENAMED_FROM_KEPT: &str = "cli.migrate.error.renamed_from_kept";
    pub const SQLITE_KEY_CHANGE: &str = "cli.migrate.error.sqlite_key_change";
}
pub mod info {
    pub const COMPLETE_DOWN: &str = "cli.migrate.info.complete_down";
    pub const COMPLETE_UP: &str = "cli.migrate.info.complete_up";
    pub const CRATE_CREATED: &str = "cli.migrate.info.crate_created";
    pub const RUNNING: &str = "cli.migrate.info.running";
}
