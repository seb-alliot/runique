//! Keys of `makemigrations`.
pub mod error {
    pub const APPLIED_UNKNOWN: &str = "makemigrations.error.applied_unknown";
    pub const BELONGS_TO_UNKNOWN: &str = "makemigrations.error.belongs_to_unknown";
    pub const CANNOT_EXTRACT_ENUM_TYPE: &str = "makemigrations.error.cannot_extract_enum_type";
    pub const CANNOT_EXTRACT_TABLE_NAME: &str = "makemigrations.error.cannot_extract_table_name";
    pub const CANNOT_PARSE: &str = "makemigrations.error.cannot_parse";
    pub const CANNOT_READ_DIRECTORY: &str = "makemigrations.error.cannot_read_directory";
    pub const CANNOT_READ_FILE: &str = "makemigrations.error.cannot_read_file";
    pub const DATABASE_UNREACHABLE: &str = "makemigrations.error.database_unreachable";
    pub const DESTRUCTIVE_ADD_CASCADE_KEY: &str =
        "makemigrations.error.destructive_add_cascade_key";
    pub const DESTRUCTIVE_CHANGE_TYPE: &str = "makemigrations.error.destructive_change_type";
    pub const DESTRUCTIVE_DETECTED: &str = "makemigrations.error.destructive_detected";
    pub const DESTRUCTIVE_DROP_COLUMN: &str = "makemigrations.error.destructive_drop_column";
    pub const DESTRUCTIVE_DROP_KEY: &str = "makemigrations.error.destructive_drop_key";
    pub const DESTRUCTIVE_DROP_TABLE: &str = "makemigrations.error.destructive_drop_table";
    pub const DESTRUCTIVE_ENTER_ENUM: &str = "makemigrations.error.destructive_enter_enum";
    pub const DESTRUCTIVE_LEAVE_ENUM: &str = "makemigrations.error.destructive_leave_enum";
    pub const DESTRUCTIVE_MAKE_REQUIRED: &str = "makemigrations.error.destructive_make_required";
    pub const DESTRUCTIVE_NARROW_DECIMAL: &str = "makemigrations.error.destructive_narrow_decimal";
    pub const DESTRUCTIVE_NARROW_LENGTH: &str = "makemigrations.error.destructive_narrow_length";
    pub const DESTRUCTIVE_REQUIRE_FORCE: &str = "makemigrations.error.destructive_require_force";
    pub const DUPLICATE_TABLE: &str = "makemigrations.error.duplicate_table";
    pub const ENGINE_NOT_IN_FEATURES: &str = "makemigrations.error.engine_not_in_features";
    pub const ENUM_DECLARED_TWICE: &str = "makemigrations.error.enum_declared_twice";
    pub const ENUM_SNAPSHOT_MISNAMED: &str = "makemigrations.error.enum_snapshot_misnamed";
    pub const FOLDER_NAMED_RS: &str = "makemigrations.error.folder_named_rs";
    pub const INDEX_NAME_TOO_LONG: &str = "makemigrations.error.index_name_too_long";
    pub const INVALID_EXTEND: &str = "makemigrations.error.invalid_extend";
    pub const INVALID_MODEL: &str = "makemigrations.error.invalid_model";
    pub const KEY_NAME_TOO_LONG: &str = "makemigrations.error.key_name_too_long";
    pub const LONG_IDENTIFIER_DETECTED: &str = "makemigrations.error.long_identifier_detected";
    pub const LONG_IDENTIFIER_RENAME_REQUIRED: &str =
        "makemigrations.error.long_identifier_rename_required";
    pub const MODELS_IN_ONE_FILE: &str = "makemigrations.error.models_in_one_file";
    pub const PARALLEL_CHANGES: &str = "makemigrations.error.parallel_changes";
    pub const PARSE_ERROR: &str = "makemigrations.error.parse_error";
    pub const PRIMARY_KEY_CHANGED: &str = "makemigrations.error.primary_key_changed";
    pub const PROJECT_PK_CARGO: &str = "makemigrations.error.project_pk_cargo";
    pub const PROJECT_PK_NO_RUNIQUE: &str = "makemigrations.error.project_pk_no_runique";
    pub const RENAME_WITH_NEW_KEY: &str = "makemigrations.error.rename_with_new_key";
    pub const RENAMED_TWICE: &str = "makemigrations.error.renamed_twice";
    pub const SNAPSHOT_MISNAMED: &str = "makemigrations.error.snapshot_misnamed";
    pub const SNAPSHOT_UNREADABLE: &str = "makemigrations.error.snapshot_unreadable";
    pub const TYPE_CHANGE_NOT_MIGRATED: &str = "makemigrations.error.type_change_not_migrated";
    pub const TYPE_CHANGE_WRITE_BY_HAND: &str = "makemigrations.error.type_change_write_by_hand";
}
pub mod hint {
    pub const APPLY: &str = "makemigrations.hint.apply";
}
pub mod info {
    pub const FILES_READY: &str = "makemigrations.info.files_ready";
    pub const NO_CHANGES: &str = "makemigrations.info.no_changes";
    pub const PAUSED_TABLES: &str = "makemigrations.info.paused_tables";
    pub const SNAPSHOTS_UPGRADED: &str = "makemigrations.info.snapshots_upgraded";
    pub const WAITING_REMOVED: &str = "makemigrations.info.waiting_removed";
    pub const WAITING_UNCHANGED: &str = "makemigrations.info.waiting_unchanged";
}
pub mod label {
    pub const DEFAULT_LENGTH: &str = "makemigrations.label.default_length";
}
