//! Keys of `framework.forms`.
pub mod error {
    pub const AEGIS_JSON: &str = "framework.forms.error.aegis_json";
    pub const AEGIS_QUERY: &str = "framework.forms.error.aegis_query";
    pub const BODY: &str = "framework.forms.error.body";
    pub const BODY_TOO_LARGE: &str = "framework.forms.error.body_too_large";
    pub const CAPTCHA_NOT_SERVED: &str = "framework.forms.error.captcha_not_served";
    pub const CAPTCHA_UNSOLVED: &str = "framework.forms.error.captcha_unsolved";
    pub const CHECKBOX_REQUIRED: &str = "framework.forms.error.checkbox_required";
    pub const CHOICE_INVALID: &str = "framework.forms.error.choice_invalid";
    pub const CHOICE_INVALID_VALUE: &str = "framework.forms.error.choice_invalid_value";
    pub const COLOR_BAD_HEX: &str = "framework.forms.error.color_bad_hex";
    pub const COLOR_INVALID: &str = "framework.forms.error.color_invalid";
    pub const COLOR_NO_HASH: &str = "framework.forms.error.color_no_hash";
    pub const CONFIG_NOT_FOUND: &str = "framework.forms.error.config_not_found";
    pub const DATA_INVALID: &str = "framework.forms.error.data_invalid";
    pub const DATA_PASSWORD: &str = "framework.forms.error.data_password";
    pub const DATA_REQUIRED: &str = "framework.forms.error.data_required";
    pub const DATE_INVALID: &str = "framework.forms.error.date_invalid";
    pub const DATE_TOO_FAR: &str = "framework.forms.error.date_too_far";
    pub const DATE_TOO_OLD: &str = "framework.forms.error.date_too_old";
    pub const DATETIME_TOO_FAR: &str = "framework.forms.error.datetime_too_far";
    pub const DATETIME_TOO_OLD: &str = "framework.forms.error.datetime_too_old";
    pub const DB: &str = "framework.forms.error.db";
    pub const DB_CHECK: &str = "framework.forms.error.db_check";
    pub const DB_FOREIGN_KEY: &str = "framework.forms.error.db_foreign_key";
    pub const DB_NOT_NULL: &str = "framework.forms.error.db_not_null";
    pub const DELEGATED_NO_HASH: &str = "framework.forms.error.delegated_no_hash";
    pub const DELETE_LINKED: &str = "framework.forms.error.delete_linked";
    pub const DURATION_INVALID: &str = "framework.forms.error.duration_invalid";
    pub const DURATION_TOO_LONG: &str = "framework.forms.error.duration_too_long";
    pub const DURATION_TOO_SHORT: &str = "framework.forms.error.duration_too_short";
    pub const EMAIL_INVALID: &str = "framework.forms.error.email_invalid";
    pub const FIELD_LOOKS_HASHED: &str = "framework.forms.error.field_looks_hashed";
    pub const FIELD_NOT_IN_FORM: &str = "framework.forms.error.field_not_in_form";
    pub const FIELDS_REFUSED: &str = "framework.forms.error.fields_refused";
    pub const FILE_CREATE: &str = "framework.forms.error.file_create";
    pub const FILE_EXTENSION_BLOCKED: &str = "framework.forms.error.file_extension_blocked";
    pub const FILE_INVALID_AUDIO: &str = "framework.forms.error.file_invalid_audio";
    pub const FILE_INVALID_IMAGE: &str = "framework.forms.error.file_invalid_image";
    pub const FILE_INVALID_VIDEO: &str = "framework.forms.error.file_invalid_video";
    pub const FILE_MAX_COUNT: &str = "framework.forms.error.file_max_count";
    pub const FILE_REQUIRED: &str = "framework.forms.error.file_required";
    pub const FILE_TOO_LARGE: &str = "framework.forms.error.file_too_large";
    pub const FILE_TOO_LARGE_BYTES: &str = "framework.forms.error.file_too_large_bytes";
    pub const FILE_TOO_LARGE_KB: &str = "framework.forms.error.file_too_large_kb";
    pub const FILE_UNREADABLE: &str = "framework.forms.error.file_unreadable";
    pub const FILE_WRITE: &str = "framework.forms.error.file_write";
    pub const FINALIZE: &str = "framework.forms.error.finalize";
    pub const FORM_WITHOUT_HTML: &str = "framework.forms.error.form_without_html";
    pub const GLOBAL_ERRORS: &str = "framework.forms.error.global_errors";
    pub const HASH: &str = "framework.forms.error.hash";
    pub const IMAGE_TOO_TALL: &str = "framework.forms.error.image_too_tall";
    pub const IMAGE_TOO_WIDE: &str = "framework.forms.error.image_too_wide";
    pub const INTEGER_DIGITS_MAX: &str = "framework.forms.error.integer_digits_max";
    pub const INTEGER_REQUIRED: &str = "framework.forms.error.integer_required";
    pub const IP_INVALID: &str = "framework.forms.error.ip_invalid";
    pub const IPV4_ONLY: &str = "framework.forms.error.ipv4_only";
    pub const IPV6_ONLY: &str = "framework.forms.error.ipv6_only";
    pub const JSON_INVALID: &str = "framework.forms.error.json_invalid";
    pub const MAX_SIZE_ABOVE_MODEL: &str = "framework.forms.error.max_size_above_model";
    pub const MAX_SIZE_UNSUPPORTED: &str = "framework.forms.error.max_size_unsupported";
    pub const MAX_VALUE: &str = "framework.forms.error.max_value";
    pub const MEDIA_ROOT_FAILED: &str = "framework.forms.error.media_root_failed";
    pub const MIN_VALUE: &str = "framework.forms.error.min_value";
    pub const MODEL_FORM_INTEGER_REPLACED: &str =
        "framework.forms.error.model_form_integer_replaced";
    pub const MODEL_FORM_LOOSENED: &str = "framework.forms.error.model_form_loosened";
    pub const MODEL_FORM_PASSWORD_REPLACED: &str =
        "framework.forms.error.model_form_password_replaced";
    pub const MODEL_FORM_UNKNOWN_FIELD: &str = "framework.forms.error.model_form_unknown_field";
    pub const MULTIPART: &str = "framework.forms.error.multipart";
    pub const MULTIPART_STREAM: &str = "framework.forms.error.multipart_stream";
    pub const MUST_BE_CHECKED: &str = "framework.forms.error.must_be_checked";
    pub const NUMBER_INVALID: &str = "framework.forms.error.number_invalid";
    pub const NUMBER_REQUIRED: &str = "framework.forms.error.number_required";
    pub const PASSWORD_EMPTY: &str = "framework.forms.error.password_empty";
    pub const PASSWORD_EMPTY_REFUSED: &str = "framework.forms.error.password_empty_refused";
    pub const PASSWORD_LOOKS_HASHED: &str = "framework.forms.error.password_looks_hashed";
    pub const PHONE_INVALID: &str = "framework.forms.error.phone_invalid";
    pub const PRECISION_MAX: &str = "framework.forms.error.precision_max";
    pub const PRECISION_MIN: &str = "framework.forms.error.precision_min";
    pub const PUBLISH_FAILED: &str = "framework.forms.error.publish_failed";
    pub const PUBLISH_FAILED_AT: &str = "framework.forms.error.publish_failed_at";
    pub const READ_UPLOAD_FAILED: &str = "framework.forms.error.read_upload_failed";
    pub const REMOVE_STAGED_FAILED: &str = "framework.forms.error.remove_staged_failed";
    pub const RENDER_ERRORS: &str = "framework.forms.error.render_errors";
    pub const RENDER_JS: &str = "framework.forms.error.render_js";
    pub const REQUIRED: &str = "framework.forms.error.required";
    pub const SELECT_REQUIRED: &str = "framework.forms.error.select_required";
    pub const SLUG_INVALID: &str = "framework.forms.error.slug_invalid";
    pub const SLUG_NO_DASH: &str = "framework.forms.error.slug_no_dash";
    pub const SLUG_UNICODE_INVALID: &str = "framework.forms.error.slug_unicode_invalid";
    pub const STAGED_UPLOAD_FAILED: &str = "framework.forms.error.staged_upload_failed";
    pub const STAGING_LOCK_SYMLINK: &str = "framework.forms.error.staging_lock_symlink";
    pub const TEMPLATE_MISSING: &str = "framework.forms.error.template_missing";
    pub const TERA_NOT_CONFIGURED: &str = "framework.forms.error.tera_not_configured";
    pub const TEXT_FIELD_TOO_LARGE: &str = "framework.forms.error.text_field_too_large";
    pub const TIME_INVALID: &str = "framework.forms.error.time_invalid";
    pub const TIME_TOO_FAR: &str = "framework.forms.error.time_too_far";
    pub const TIME_TOO_OLD: &str = "framework.forms.error.time_too_old";
    pub const TOO_LONG: &str = "framework.forms.error.too_long";
    pub const TOO_SHORT: &str = "framework.forms.error.too_short";
    pub const UNIQUE_CONSTRAINT_VIOLATED: &str = "framework.forms.error.unique_constraint_violated";
    pub const UNIQUE_FIELD_TAKEN: &str = "framework.forms.error.unique_field_taken";
    pub const UNIQUE_FIELDS_TAKEN: &str = "framework.forms.error.unique_fields_taken";
    pub const UNIQUE_VALUE_TAKEN: &str = "framework.forms.error.unique_value_taken";
    pub const UPLOAD_DESTINATION_INVALID: &str = "framework.forms.error.upload_destination_invalid";
    pub const UPLOAD_DIR: &str = "framework.forms.error.upload_dir";
    pub const UPLOAD_DIR_FAILED: &str = "framework.forms.error.upload_dir_failed";
    pub const UPLOAD_ESCAPES_ROOT: &str = "framework.forms.error.upload_escapes_root";
    pub const UPLOAD_FAILED: &str = "framework.forms.error.upload_failed";
    pub const UPLOAD_NO_LONGER_STAGED: &str = "framework.forms.error.upload_no_longer_staged";
    pub const UPLOAD_NOT_A_DIRECTORY: &str = "framework.forms.error.upload_not_a_directory";
    pub const UPLOAD_NOT_REAL_DIRECTORY: &str = "framework.forms.error.upload_not_real_directory";
    pub const UPLOAD_NOT_REGULAR_FILE: &str = "framework.forms.error.upload_not_regular_file";
    pub const UPLOAD_NOT_STAGED: &str = "framework.forms.error.upload_not_staged";
    pub const UPLOAD_TO_INVALID: &str = "framework.forms.error.upload_to_invalid";
    pub const UPLOAD_TOO_LARGE: &str = "framework.forms.error.upload_too_large";
    pub const URL_INVALID: &str = "framework.forms.error.url_invalid";
    pub const UUID_INVALID: &str = "framework.forms.error.uuid_invalid";
    pub const VALIDATION_ERRORS: &str = "framework.forms.error.validation_errors";
    pub const VALIDATION_OVERFLOW: &str = "framework.forms.error.validation_overflow";
    pub const VALUE_UNCONVERTIBLE: &str = "framework.forms.error.value_unconvertible";
}
pub mod hint {
    pub const CAPTCHA_FAILED: &str = "framework.forms.hint.captcha_failed";
    pub const CAPTCHA_NO_SCRIPT: &str = "framework.forms.hint.captcha_no_script";
    pub const CAPTCHA_PLACE: &str = "framework.forms.hint.captcha_place";
    pub const CAPTCHA_ROTATE: &str = "framework.forms.hint.captcha_rotate";
    pub const CAPTCHA_SLIDE: &str = "framework.forms.hint.captcha_slide";
    pub const CAPTCHA_SOLVED: &str = "framework.forms.hint.captcha_solved";
    pub const CAPTCHA_SOUND: &str = "framework.forms.hint.captcha_sound";
    pub const CAPTCHA_SOUND_FAILED: &str = "framework.forms.hint.captcha_sound_failed";
    pub const CAPTCHA_UNAVAILABLE: &str = "framework.forms.hint.captcha_unavailable";
    pub const DIMENSIONS_MAX: &str = "framework.forms.hint.dimensions_max";
    pub const DURATION: &str = "framework.forms.hint.duration";
    pub const EXTENSIONS: &str = "framework.forms.hint.extensions";
    pub const FILES_MAX: &str = "framework.forms.hint.files_max";
    pub const IP: &str = "framework.forms.hint.ip";
    pub const IP_V4: &str = "framework.forms.hint.ip_v4";
    pub const IP_V6: &str = "framework.forms.hint.ip_v6";
    pub const JSON: &str = "framework.forms.hint.json";
    pub const PERCENT: &str = "framework.forms.hint.percent";
    pub const SIZE_MAX: &str = "framework.forms.hint.size_max";
    pub const SIZE_MAX_BYTES: &str = "framework.forms.hint.size_max_bytes";
    pub const SIZE_MAX_KB: &str = "framework.forms.hint.size_max_kb";
    pub const SLUG: &str = "framework.forms.hint.slug";
    pub const UUID: &str = "framework.forms.hint.uuid";
}
pub mod label {
    pub const CAPTCHA_ANGLE: &str = "framework.forms.label.captcha_angle";
    pub const CAPTCHA_CHECK: &str = "framework.forms.label.captcha_check";
    pub const CAPTCHA_CODE: &str = "framework.forms.label.captcha_code";
    pub const CAPTCHA_HORIZONTAL: &str = "framework.forms.label.captcha_horizontal";
    pub const CAPTCHA_LISTEN: &str = "framework.forms.label.captcha_listen";
    pub const CAPTCHA_RENEW: &str = "framework.forms.label.captcha_renew";
    pub const CAPTCHA_SOUND: &str = "framework.forms.label.captcha_sound";
    pub const CAPTCHA_VERTICAL: &str = "framework.forms.label.captcha_vertical";
    pub const DIGITS_BEFORE_POINT: &str = "framework.forms.label.digits_before_point";
    pub const NO_LIMIT: &str = "framework.forms.label.no_limit";
}
pub mod log {
    pub const ABANDONED_STAGING_DIRECTORY_NOT_REMOVED: &str =
        "framework.forms.log.abandoned_staging_directory_not_removed";
    pub const ANTI_BOT_FILLED: &str = "framework.forms.log.anti_bot_filled";
    pub const ANTI_BOT_READ_NAME: &str = "framework.forms.log.anti_bot_read_name";
    pub const BINARY_FIELD_STAGED_UPLOAD_REMOVAL_FAILED: &str =
        "framework.forms.log.binary_field_staged_upload_removal_failed";
    pub const BINARY_FIELD_STAGED_UPLOAD_SIZE_UNREADABLE: &str =
        "framework.forms.log.binary_field_staged_upload_size_unreadable";
    pub const BINARY_FIELD_SUBMITTED_VALUE_NOT_STAGED: &str =
        "framework.forms.log.binary_field_submitted_value_not_staged";
    pub const BINARY_FIELD_VALUE_NO_LONGER_STAGED: &str =
        "framework.forms.log.binary_field_value_no_longer_staged";
    pub const BOOLEAN_FIELD_REFUSED: &str = "framework.forms.log.boolean_field_refused";
    pub const BOOLEAN_NOT_BOX_VALUE: &str = "framework.forms.log.boolean_not_box_value";
    pub const BOOLEAN_UNCHECKED_REQUIRED: &str = "framework.forms.log.boolean_unchecked_required";
    pub const CLEANED_CONVERSION_FAILED: &str = "framework.forms.log.cleaned_conversion_failed";
    pub const CLEANUP_FILES_REMOVE_FAILED: &str = "framework.forms.log.cleanup_files_remove_failed";
    pub const FIELD_REGISTERED: &str = "framework.forms.log.field_registered";
    pub const FIELD_RENDER_FAILED: &str = "framework.forms.log.field_render_failed";
    pub const FILE_FIELD_SUBMITTED_VALUE_NOT_STAGED: &str =
        "framework.forms.log.file_field_submitted_value_not_staged";
    pub const FILE_FIELD_UPLOAD_SIZE_UNREADABLE_REFUSED: &str =
        "framework.forms.log.file_field_upload_size_unreadable_refused";
    pub const FILE_SENT_FIELD_THAT_TAKES_NONE: &str =
        "framework.forms.log.file_sent_field_that_takes_none";
    pub const FINALIZE_ERROR: &str = "framework.forms.log.finalize_error";
    pub const FINALIZE_OK: &str = "framework.forms.log.finalize_ok";
    pub const FORM_DATABASE_ERROR: &str = "framework.forms.log.form_database_error";
    pub const FORM_RENDER_FAILED: &str = "framework.forms.log.form_render_failed";
    pub const FORM_WRITE_FAILED: &str = "framework.forms.log.form_write_failed";
    pub const HONEYPOT_RENDER: &str = "framework.forms.log.honeypot_render";
    pub const IMAGE_FIELD_DIMENSION_READ_TASK_FAILED: &str =
        "framework.forms.log.image_field_dimension_read_task_failed";
    pub const IMAGE_FIELD_DIMENSIONS_UNREADABLE_REFUSED: &str =
        "framework.forms.log.image_field_dimensions_unreadable_refused";
    pub const JS_ABSOLUTE: &str = "framework.forms.log.js_absolute";
    pub const JS_NOT_JS: &str = "framework.forms.log.js_not_js";
    pub const JS_TRAVERSAL: &str = "framework.forms.log.js_traversal";
    pub const MEDIA_FIELD_SUBMITTED_VALUE_NOT_STAGED: &str =
        "framework.forms.log.media_field_submitted_value_not_staged";
    pub const PUBLISHED_UPLOAD_ROLLBACK_FAILED: &str =
        "framework.forms.log.published_upload_rollback_failed";
    pub const REMOVE_OVERSIZED: &str = "framework.forms.log.remove_oversized";
    pub const REMOVE_REPLACED: &str = "framework.forms.log.remove_replaced";
    pub const RENDER_ERROR: &str = "framework.forms.log.render_error";
    pub const RENDER_START: &str = "framework.forms.log.render_start";
    pub const RENDERED_OK: &str = "framework.forms.log.rendered_ok";
    pub const SET_VALUE: &str = "framework.forms.log.set_value";
    pub const SET_VALUE_CHECKBOX_ABSENT_FALSE: &str =
        "framework.forms.log.set_value_checkbox_absent_false";
    pub const SET_VALUE_HIDDEN: &str = "framework.forms.log.set_value_hidden";
    pub const SKIPPING_JS_FILE: &str = "framework.forms.log.skipping_js_file";
    pub const STAGED_UPLOAD_DIRECTORY_NOT_REMOVED: &str =
        "framework.forms.log.staged_upload_directory_not_removed";
    pub const STAGING_DIRECTORY_NOT_CREATED: &str =
        "framework.forms.log.staging_directory_not_created";
    pub const STAGING_DIRECTORY_NOT_LOCKED: &str =
        "framework.forms.log.staging_directory_not_locked";
    pub const UNSUPPORTED_COLUMN: &str = "framework.forms.log.unsupported_column";
    pub const UPLOAD_FOLDER_NOT_SWEPT: &str = "framework.forms.log.upload_folder_not_swept";
    pub const UPLOAD_NOT_WRITTEN: &str = "framework.forms.log.upload_not_written";
    pub const VALIDATE: &str = "framework.forms.log.validate";
    pub const VALIDATE_FIELDS_RESULT: &str = "framework.forms.log.validate_fields_result";
    pub const VALIDATION_FAILED: &str = "framework.forms.log.validation_failed";
}
