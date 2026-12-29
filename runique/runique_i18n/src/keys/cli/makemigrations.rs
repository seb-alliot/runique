//! Keys of `cli.makemigrations`.
pub mod error {
    pub const APPLIED_UNKNOWN: &str = "cli.makemigrations.error.applied_unknown";
    pub const BELONGS_TO_COLUMN_UNKNOWN: &str =
        "cli.makemigrations.error.belongs_to_column_unknown";
    pub const BELONGS_TO_COLUMNS_NOT_UNIQUE: &str =
        "cli.makemigrations.error.belongs_to_columns_not_unique";
    pub const BELONGS_TO_SEVERAL_FIELDS_KEY: &str =
        "cli.makemigrations.error.belongs_to_several_fields_key";
    pub const BELONGS_TO_UNKNOWN: &str = "cli.makemigrations.error.belongs_to_unknown";
    pub const CANNOT_EXTRACT_ENUM_TYPE: &str = "cli.makemigrations.error.cannot_extract_enum_type";
    pub const CANNOT_EXTRACT_TABLE_NAME: &str =
        "cli.makemigrations.error.cannot_extract_table_name";
    pub const CANNOT_PARSE: &str = "cli.makemigrations.error.cannot_parse";
    pub const CANNOT_READ_DIRECTORY: &str = "cli.makemigrations.error.cannot_read_directory";
    pub const CANNOT_READ_FILE: &str = "cli.makemigrations.error.cannot_read_file";
    pub const COLUMN_NOT_INDEXED: &str = "cli.makemigrations.error.column_not_indexed";
    pub const COLUMN_POSTGRES_ONLY: &str = "cli.makemigrations.error.column_postgres_only";
    pub const COLUMN_RENAMED_TWICE: &str = "cli.makemigrations.error.column_renamed_twice";
    pub const DESTRUCTIVE_ADD_CASCADE_KEY: &str =
        "cli.makemigrations.error.destructive_add_cascade_key";
    pub const DESTRUCTIVE_ADD_REQUIRED: &str = "cli.makemigrations.error.destructive_add_required";
    pub const DESTRUCTIVE_CHANGE_TYPE: &str = "cli.makemigrations.error.destructive_change_type";
    pub const DESTRUCTIVE_DETECTED: &str = "cli.makemigrations.error.destructive_detected";
    pub const DESTRUCTIVE_DROP_COLUMN: &str = "cli.makemigrations.error.destructive_drop_column";
    pub const DESTRUCTIVE_DROP_ENUM_TYPE: &str =
        "cli.makemigrations.error.destructive_drop_enum_type";
    pub const DESTRUCTIVE_DROP_KEY: &str = "cli.makemigrations.error.destructive_drop_key";
    pub const DESTRUCTIVE_DROP_TABLE: &str = "cli.makemigrations.error.destructive_drop_table";
    pub const DESTRUCTIVE_ENTER_ENUM: &str = "cli.makemigrations.error.destructive_enter_enum";
    pub const DESTRUCTIVE_LEAVE_ENUM: &str = "cli.makemigrations.error.destructive_leave_enum";
    pub const DESTRUCTIVE_MAKE_REQUIRED: &str =
        "cli.makemigrations.error.destructive_make_required";
    pub const DESTRUCTIVE_MERGE_ENUM_VALUE: &str =
        "cli.makemigrations.error.destructive_merge_enum_value";
    pub const DESTRUCTIVE_NARROW_DECIMAL: &str =
        "cli.makemigrations.error.destructive_narrow_decimal";
    pub const DESTRUCTIVE_NARROW_LENGTH: &str =
        "cli.makemigrations.error.destructive_narrow_length";
    pub const DESTRUCTIVE_REQUIRE_FORCE: &str =
        "cli.makemigrations.error.destructive_require_force";
    pub const DUPLICATE_TABLE: &str = "cli.makemigrations.error.duplicate_table";
    pub const ENTITY_FILE_TWICE: &str = "cli.makemigrations.error.entity_file_twice";
    pub const ENUM_DECLARED_TWICE: &str = "cli.makemigrations.error.enum_declared_twice";
    pub const ENUM_SNAPSHOT_MISNAMED: &str = "cli.makemigrations.error.enum_snapshot_misnamed";
    pub const ENUM_VALUE_WITHOUT_CHANGE: &str =
        "cli.makemigrations.error.enum_value_without_change";
    pub const EXTENSION_POSTGRES_ONLY: &str = "cli.makemigrations.error.extension_postgres_only";
    pub const FILE_EXISTS: &str = "cli.makemigrations.error.file_exists";
    pub const FOLDER_NAMED_RS: &str = "cli.makemigrations.error.folder_named_rs";
    pub const INDEX_NAME_TOO_LONG: &str = "cli.makemigrations.error.index_name_too_long";
    pub const INDEX_PARTIAL_UNSUPPORTED: &str =
        "cli.makemigrations.error.index_partial_unsupported";
    pub const INDEX_POSTGRES_ONLY: &str = "cli.makemigrations.error.index_postgres_only";
    pub const INVALID_EXTEND: &str = "cli.makemigrations.error.invalid_extend";
    pub const INVALID_MODEL: &str = "cli.makemigrations.error.invalid_model";
    pub const KEY_COLUMNS_NOT_UNIQUE_YET: &str =
        "cli.makemigrations.error.key_columns_not_unique_yet";
    pub const KEY_COLUMNS_STILL_USED: &str = "cli.makemigrations.error.key_columns_still_used";
    pub const KEY_NAME_TOO_LONG: &str = "cli.makemigrations.error.key_name_too_long";
    pub const LONG_IDENTIFIER_DETECTED: &str = "cli.makemigrations.error.long_identifier_detected";
    pub const LONG_IDENTIFIER_RENAME_REQUIRED: &str =
        "cli.makemigrations.error.long_identifier_rename_required";
    pub const MIGRATIONS_WAITING: &str = "cli.makemigrations.error.migrations_waiting";
    pub const MODELS_IN_ONE_FILE: &str = "cli.makemigrations.error.models_in_one_file";
    pub const PARALLEL_CHANGES: &str = "cli.makemigrations.error.parallel_changes";
    pub const PARSE_ERROR: &str = "cli.makemigrations.error.parse_error";
    pub const PRIMARY_KEY_CHANGED: &str = "cli.makemigrations.error.primary_key_changed";
    pub const RENAMED_TWICE: &str = "cli.makemigrations.error.renamed_twice";
    pub const SEE_ERRORS: &str = "cli.makemigrations.error.see_errors";
    pub const SNAPSHOT_MISNAMED: &str = "cli.makemigrations.error.snapshot_misnamed";
    pub const SNAPSHOT_UNREADABLE: &str = "cli.makemigrations.error.snapshot_unreadable";
    pub const TABLES_DIFFER_BY_CASE: &str = "cli.makemigrations.error.tables_differ_by_case";
    pub const VALUE_NOT_TAKEN: &str = "cli.makemigrations.error.value_not_taken";
}
pub mod hint {
    pub const APPLY: &str = "cli.makemigrations.hint.apply";
}
pub mod info {
    pub const DESTRUCTIVE_TABLE: &str = "cli.makemigrations.info.destructive_table";
    pub const FILES_READY: &str = "cli.makemigrations.info.files_ready";
    pub const FOLLOWED_TABLE: &str = "cli.makemigrations.info.followed_table";
    pub const LIB_UPDATED: &str = "cli.makemigrations.info.lib_updated";
    pub const NO_CHANGES: &str = "cli.makemigrations.info.no_changes";
    pub const NO_COMMON_VALUE: &str = "cli.makemigrations.info.no_common_value";
    pub const PAUSED_TABLES: &str = "cli.makemigrations.info.paused_tables";
    pub const REFUSED_TABLES: &str = "cli.makemigrations.info.refused_tables";
    pub const WAITING_REMOVED: &str = "cli.makemigrations.info.waiting_removed";
    pub const WAITING_UNCHANGED: &str = "cli.makemigrations.info.waiting_unchanged";
}
pub mod label {
    pub const ANSWER_NO: &str = "cli.makemigrations.label.answer_no";
    pub const ANSWER_YES: &str = "cli.makemigrations.label.answer_yes";
    pub const COLUMN_VALUE: &str = "cli.makemigrations.label.column_value";
    pub const DEFAULT_LENGTH: &str = "cli.makemigrations.label.default_length";
    pub const DESTRUCTIVE_APPLY: &str = "cli.makemigrations.label.destructive_apply";
    pub const GIVE_VALUE: &str = "cli.makemigrations.label.give_value";
    pub const GIVE_VALUE_TO_EMPTY: &str = "cli.makemigrations.label.give_value_to_empty";
    pub const REQUIRED_COLUMN: &str = "cli.makemigrations.label.required_column";
    pub const SET_ASIDE: &str = "cli.makemigrations.label.set_aside";
}
