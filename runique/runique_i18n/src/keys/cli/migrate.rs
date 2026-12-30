//! Keys of `cli.migrate`.
pub mod error {
    pub const CARGO_MISSING: &str = "cli.migrate.error.cargo_missing";
    pub const CHANGED_FROM_KEPT: &str = "cli.migrate.error.changed_from_kept";
    pub const COLUMN_WITHOUT_VALUE: &str = "cli.migrate.error.column_without_value";
    pub const DOWN_CHANGE_UNKNOWN: &str = "cli.migrate.error.down_change_unknown";
    pub const DOWN_NO_COMMON_VALUE: &str = "cli.migrate.error.down_no_common_value";
    pub const DOWN_VALUE_HELD: &str = "cli.migrate.error.down_value_held";
    pub const DOWN_VALUES_MISSING: &str = "cli.migrate.error.down_values_missing";
    pub const ENGINE_DEFAULTED: &str = "cli.migrate.error.engine_defaulted";
    pub const ENGINE_UNSUPPORTED: &str = "cli.migrate.error.engine_unsupported";
    pub const ENUM_ROWS_WITHOUT_VALUE: &str = "cli.migrate.error.enum_rows_without_value";
    pub const EXTENSION_NOT_CREATED: &str = "cli.migrate.error.extension_not_created";
    pub const FAILED: &str = "cli.migrate.error.failed";
    pub const FOREIGN_KEYS_BROKEN: &str = "cli.migrate.error.foreign_keys_broken";
    pub const MYSQL_DIFFERENT: &str = "cli.migrate.error.mysql_different";
    pub const MYSQL_NOT_READ: &str = "cli.migrate.error.mysql_not_read";
    pub const MYSQL_NOT_SEEN: &str = "cli.migrate.error.mysql_not_seen";
    pub const MYSQL_NOT_UNDONE: &str = "cli.migrate.error.mysql_not_undone";
    pub const MYSQL_ROWS_NOT_BACK: &str = "cli.migrate.error.mysql_rows_not_back";
    pub const MYSQL_UNDONE: &str = "cli.migrate.error.mysql_undone";
    pub const REBUILD_COLUMN_MISSING: &str = "cli.migrate.error.rebuild_column_missing";
    pub const REBUILD_KEY_MISSING: &str = "cli.migrate.error.rebuild_key_missing";
    pub const REBUILD_KEYS_ENFORCED: &str = "cli.migrate.error.rebuild_keys_enforced";
    pub const REBUILD_NOT_CARRIED: &str = "cli.migrate.error.rebuild_not_carried";
    pub const REBUILD_NOT_UUID: &str = "cli.migrate.error.rebuild_not_uuid";
    pub const SEE_ERRORS: &str = "cli.migrate.error.see_errors";
    pub const SQLITE_KEY_NAME: &str = "cli.migrate.error.sqlite_key_name";
}
pub mod info {
    pub const APPLIED_BEFORE_FAILURE: &str = "cli.migrate.info.applied_before_failure";
    pub const COMPLETE_DOWN: &str = "cli.migrate.info.complete_down";
    pub const COMPLETE_UP: &str = "cli.migrate.info.complete_up";
    pub const CRATE_CREATED: &str = "cli.migrate.info.crate_created";
    pub const DOWN_BEFORE_FAILURE: &str = "cli.migrate.info.down_before_failure";
    pub const DOWN_KEPT: &str = "cli.migrate.info.down_kept";
    pub const DOWN_NAMES_LEFT: &str = "cli.migrate.info.down_names_left";
    pub const DOWN_UNDONE: &str = "cli.migrate.info.down_undone";
    pub const FINISHED: &str = "cli.migrate.info.finished";
    pub const RUNNING: &str = "cli.migrate.info.running";
    pub const SNAPSHOTS_UPGRADED: &str = "cli.migrate.info.snapshots_upgraded";
}
pub mod label {
    pub const DOWN_ENUM_VALUE: &str = "cli.migrate.label.down_enum_value";
    pub const DOWN_REQUIRED_COLUMN: &str = "cli.migrate.label.down_required_column";
    pub const DOWN_STOP: &str = "cli.migrate.label.down_stop";
}
