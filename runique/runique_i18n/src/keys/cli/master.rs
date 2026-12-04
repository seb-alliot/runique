//! Keys of `cli.master`.
pub mod error {
    pub const CRATE_MISSING: &str = "cli.master.error.crate_missing";
    pub const DATABASE_UNREACHABLE: &str = "cli.master.error.database_unreachable";
    pub const ENGINE_CHANGED: &str = "cli.master.error.engine_changed";
    pub const ENGINE_NOT_IN_FEATURES: &str = "cli.master.error.engine_not_in_features";
    pub const MIGRATION_MANIFEST_UNREADABLE: &str =
        "cli.master.error.migration_manifest_unreadable";
    pub const PROJECT_PK_CARGO: &str = "cli.master.error.project_pk_cargo";
    pub const PROJECT_PK_NO_RUNIQUE: &str = "cli.master.error.project_pk_no_runique";
}
pub mod info {
    pub const WAITING_LOCK: &str = "cli.master.info.waiting_lock";
}
