//! Keys of `framework.build`.
pub mod error {
    pub const ACME_DOMAIN_MISSING: &str = "framework.build.error.acme_domain_missing";
    pub const ACME_EMAIL_MISSING: &str = "framework.build.error.acme_email_missing";
    pub const ADMIN_ACCOUNTS_NOT_USERS_TABLE: &str =
        "framework.build.error.admin_accounts_not_users_table";
    pub const ADMIN_ACTION_NOT_WRITTEN_ON_EDIT: &str =
        "framework.build.error.admin_action_not_written_on_edit";
    pub const ADMIN_ACTION_ON_OWNER: &str = "framework.build.error.admin_action_on_owner";
    pub const ADMIN_ACTION_ON_PRIMARY_KEY: &str =
        "framework.build.error.admin_action_on_primary_key";
    pub const ADMIN_ACTION_OWN_RULES: &str = "framework.build.error.admin_action_own_rules";
    pub const ADMIN_ACTION_VALUE_DOES_NOT_FIT: &str =
        "framework.build.error.admin_action_value_does_not_fit";
    pub const ADMIN_ACTION_VALUE_TWICE: &str = "framework.build.error.admin_action_value_twice";
    pub const ADMIN_COLUMN_NOT_IN_DISPLAY: &str =
        "framework.build.error.admin_column_not_in_display";
    pub const ADMIN_COMPONENT_TRIAL_FAILED: &str =
        "framework.build.error.admin_component_trial_failed";
    pub const ADMIN_FIELD_CANNOT_HOLD_TYPE: &str =
        "framework.build.error.admin_field_cannot_hold_type";
    pub const ADMIN_FIELD_NOT_IN_CUSTOM_FORM: &str =
        "framework.build.error.admin_field_not_in_custom_form";
    pub const ADMIN_FIELD_NOT_IN_FIELDS: &str = "framework.build.error.admin_field_not_in_fields";
    pub const ADMIN_FIELD_NOT_IN_MODEL_FORM: &str =
        "framework.build.error.admin_field_not_in_model_form";
    pub const ADMIN_FIELD_READONLY_AND_CREATE_ONLY: &str =
        "framework.build.error.admin_field_readonly_and_create_only";
    pub const ADMIN_FILE_REPLACED: &str = "framework.build.error.admin_file_replaced";
    pub const ADMIN_LABEL_NOT_IN_FIELDS: &str = "framework.build.error.admin_label_not_in_fields";
    pub const ADMIN_MODEL_FRAMEWORK_KEY: &str = "framework.build.error.admin_model_framework_key";
    pub const ADMIN_MODEL_INVALID: &str = "framework.build.error.admin_model_invalid";
    pub const ADMIN_MODEL_TWICE: &str = "framework.build.error.admin_model_twice";
    pub const ADMIN_MODEL_TWICE_ACCOUNTS: &str = "framework.build.error.admin_model_twice_accounts";
    pub const ADMIN_MODEL_TWICE_GROUPS: &str = "framework.build.error.admin_model_twice_groups";
    pub const ADMIN_OVERRIDE_GLOBAL_PAGE: &str = "framework.build.error.admin_override_global_page";
    pub const ADMIN_OVERRIDE_UNSAFE_CHAR: &str = "framework.build.error.admin_override_unsafe_char";
    pub const ADMIN_PREFIX_EMPTY: &str = "framework.build.error.admin_prefix_empty";
    pub const ADMIN_PREFIX_PARAMETER: &str = "framework.build.error.admin_prefix_parameter";
    pub const ADMIN_RANK_FLAG_IN_FIELDS: &str = "framework.build.error.admin_rank_flag_in_fields";
    pub const ADMIN_REQUIRED_MISSING: &str = "framework.build.error.admin_required_missing";
    pub const ADMIN_REQUIRED_READONLY: &str = "framework.build.error.admin_required_readonly";
    pub const ADMIN_ROUTE_DETAIL_NOT_ABSOLUTE: &str =
        "framework.build.error.admin_route_detail_not_absolute";
    pub const ADMIN_ROUTE_NAME_TAKEN: &str = "framework.build.error.admin_route_name_taken";
    pub const ADMIN_ROUTE_NAME_TWICE: &str = "framework.build.error.admin_route_name_twice";
    pub const ADMIN_ROUTE_NOT_ABSOLUTE: &str = "framework.build.error.admin_route_not_absolute";
    pub const ADMIN_ROUTE_OVERLAPS_ADMIN: &str = "framework.build.error.admin_route_overlaps_admin";
    pub const ADMIN_ROUTE_OVERLAPS_PUBLIC: &str =
        "framework.build.error.admin_route_overlaps_public";
    pub const ADMIN_ROUTE_TWICE: &str = "framework.build.error.admin_route_twice";
    pub const ADMIN_ROUTE_UNKNOWN_MODEL: &str = "framework.build.error.admin_route_unknown_model";
    pub const ADMIN_ROUTES_WITHOUT_ADMIN: &str = "framework.build.error.admin_routes_without_admin";
    pub const ADMIN_SEARCH_HELP_WITHOUT_SEARCH: &str =
        "framework.build.error.admin_search_help_without_search";
    pub const ADMIN_SECRET_COLUMN_IN_LIST: &str =
        "framework.build.error.admin_secret_column_in_list";
    pub const ADMIN_SECRET_REQUIRED: &str = "framework.build.error.admin_secret_required";
    pub const ADMIN_STYLESHEET_MISSING: &str = "framework.build.error.admin_stylesheet_missing";
    pub const ADMIN_VIEW_OVERRIDDEN_TWICE: &str =
        "framework.build.error.admin_view_overridden_twice";
    pub const ADMIN_VIEW_REPLACED_TWICE: &str = "framework.build.error.admin_view_replaced_twice";
    pub const ADMIN_WITH_FORM_CANNOT_HOLD_TYPE: &str =
        "framework.build.error.admin_with_form_cannot_hold_type";
    pub const ADMIN_WITH_FORM_MISSING_REQUIRED: &str =
        "framework.build.error.admin_with_form_missing_required";
    pub const ADMIN_WITH_FORM_RANK_FLAG: &str = "framework.build.error.admin_with_form_rank_flag";
    pub const ADMIN_WITH_FORM_SECRET: &str = "framework.build.error.admin_with_form_secret";
    pub const ADMIN_WITH_FORM_UNKNOWN: &str = "framework.build.error.admin_with_form_unknown";
    pub const BLOCK_COMPONENT_PARAM: &str = "framework.build.error.block_component_param";
    pub const BLOCK_COMPONENT_REQUIRED: &str = "framework.build.error.block_component_required";
    pub const BLOCK_COMPONENT_TYPE: &str = "framework.build.error.block_component_type";
    pub const BLOCK_COMPONENT_UNKNOWN: &str = "framework.build.error.block_component_unknown";
    pub const BLOCK_COMPOSED_TWICE: &str = "framework.build.error.block_composed_twice";
    pub const BLOCK_IN_ITSELF: &str = "framework.build.error.block_in_itself";
    pub const BLOCK_MARKER: &str = "framework.build.error.block_marker";
    pub const CACHE_CONTROL_INVALID: &str = "framework.build.error.cache_control_invalid";
    pub const CAPTCHA_IMAGE_UNREADABLE: &str = "framework.build.error.captcha_image_unreadable";
    pub const CAPTCHA_IMAGES_EMPTY: &str = "framework.build.error.captcha_images_empty";
    pub const CHECK_FAILED: &str = "framework.build.error.check_failed";
    pub const COMPONENT_CSRF_IN_FORM: &str = "framework.build.error.component_csrf_in_form";
    pub const COMPONENT_CSRF_NOT_DECLARED: &str =
        "framework.build.error.component_csrf_not_declared";
    pub const COMPONENT_DEFINED_TWICE: &str = "framework.build.error.component_defined_twice";
    pub const COMPONENT_FILE_CLOSED: &str = "framework.build.error.component_file_closed";
    pub const COMPONENT_FILE_REPLACED: &str = "framework.build.error.component_file_replaced";
    pub const COMPONENT_NAME_RESERVED: &str = "framework.build.error.component_name_reserved";
    pub const COMPONENT_NOT_DEFINED: &str = "framework.build.error.component_not_defined";
    pub const COMPONENT_NOT_READY: &str = "framework.build.error.component_not_ready";
    pub const COMPONENT_PARAM_NOT_DECLARED: &str =
        "framework.build.error.component_param_not_declared";
    pub const COMPONENT_PARAM_NOT_PASSED: &str = "framework.build.error.component_param_not_passed";
    pub const COMPONENT_PARAM_TYPE: &str = "framework.build.error.component_param_type";
    pub const COMPONENT_REPLACED_TWICE: &str = "framework.build.error.component_replaced_twice";
    pub const COMPONENT_VARIABLE_NOT_DECLARED: &str =
        "framework.build.error.component_variable_not_declared";
    pub const COMPONENT_VARIABLE_NOT_DECLARED_HINT: &str =
        "framework.build.error.component_variable_not_declared_hint";
    pub const CORS_WILDCARD_CREDENTIALS: &str = "framework.build.error.cors_wildcard_credentials";
    pub const CSP_ITEM_CONFLICT: &str = "framework.build.error.csp_item_conflict";
    pub const DB_CONNECT_FAILED: &str = "framework.build.error.db_connect_failed";
    pub const DB_MISSING: &str = "framework.build.error.db_missing";
    pub const DB_REQUIRED: &str = "framework.build.error.db_required";
    pub const DEV_BLOCK_REMOVED: &str = "framework.build.error.dev_block_removed";
    pub const DRIVER_NOT_ENABLED: &str = "framework.build.error.driver_not_enabled";
    pub const EXTERNAL_OUTPUTS_IGNORED: &str = "framework.build.error.external_outputs_ignored";
    pub const LANG_UNKNOWN: &str = "framework.build.error.lang_unknown";
    pub const LINKED_HOST_NOT_A_NAME: &str = "framework.build.error.linked_host_not_a_name";
    pub const LINKED_HOSTS_WITHOUT_PARENT: &str =
        "framework.build.error.linked_hosts_without_parent";
    pub const LOCALES_INVALID: &str = "framework.build.error.locales_invalid";
    pub const MAILER_MISSING: &str = "framework.build.error.mailer_missing";
    pub const MEDIA_ROOT_UNUSABLE: &str = "framework.build.error.media_root_unusable";
    pub const NOT_READY: &str = "framework.build.error.not_ready";
    pub const PORT_RESERVED: &str = "framework.build.error.port_reserved";
    pub const PUBLIC_URL_MISSING: &str = "framework.build.error.public_url_missing";
    pub const SCHEMA_NO_PRIMARY_KEY: &str = "framework.build.error.schema_no_primary_key";
    pub const SECRET_KEY_WEAK: &str = "framework.build.error.secret_key_weak";
    pub const SUBSCRIBER_ALREADY_INSTALLED: &str =
        "framework.build.error.subscriber_already_installed";
    pub const TEMPLATE_FAILED: &str = "framework.build.error.template_failed";
    pub const TIMEZONE_UNKNOWN: &str = "framework.build.error.timezone_unknown";
    pub const TYPESCRIPT_COMMAND_INVALID: &str = "framework.build.error.typescript_command_invalid";
    pub const TYPESCRIPT_ENV_INVALID: &str = "framework.build.error.typescript_env_invalid";
    pub const TYPESCRIPT_ENV_RESERVED: &str = "framework.build.error.typescript_env_reserved";
    pub const TYPESCRIPT_HEADER_REFUSED: &str = "framework.build.error.typescript_header_refused";
    pub const TYPESCRIPT_NOT_READY: &str = "framework.build.error.typescript_not_ready";
    pub const TYPESCRIPT_PREFIX_CONFLICT: &str = "framework.build.error.typescript_prefix_conflict";
    pub const TYPESCRIPT_PREFIX_INVALID: &str = "framework.build.error.typescript_prefix_invalid";
    pub const TYPESCRIPT_SPAWN_FAILED: &str = "framework.build.error.typescript_spawn_failed";
    pub const TYPESCRIPT_TIMEOUT_ZERO: &str = "framework.build.error.typescript_timeout_zero";
    pub const VALIDATION_FAILED: &str = "framework.build.error.validation_failed";
}
pub mod hint {
    pub const ACME_DOMAIN_MISSING: &str = "framework.build.hint.acme_domain_missing";
    pub const ACME_EMAIL_MISSING: &str = "framework.build.hint.acme_email_missing";
    pub const ADMIN_PREFIX_EMPTY: &str = "framework.build.hint.admin_prefix_empty";
    pub const CACHE_CONTROL_INVALID: &str = "framework.build.hint.cache_control_invalid";
    pub const DB_REQUIRED: &str = "framework.build.hint.db_required";
    pub const MAILER_MISSING: &str = "framework.build.hint.mailer_missing";
    pub const MEDIA_ROOT_UNUSABLE: &str = "framework.build.hint.media_root_unusable";
    pub const PUBLIC_URL_MISSING: &str = "framework.build.hint.public_url_missing";
    pub const SECRET_KEY_WEAK: &str = "framework.build.hint.secret_key_weak";
}
pub mod label {
    pub const CONTEXT: &str = "framework.build.label.context";
    pub const SUGGESTION: &str = "framework.build.label.suggestion";
}
pub mod log {
    pub const DEBUG_IN_PROD: &str = "framework.build.log.debug_in_prod";
    pub const HSTS_PRELOAD_SET_BUT_COMBO_INVALID: &str =
        "framework.build.log.hsts_preload_set_but_combo_invalid";
    pub const LOCALES_MISSING: &str = "framework.build.log.locales_missing";
    pub const LOCALES_PLACEHOLDERS: &str = "framework.build.log.locales_placeholders";
    pub const LOCALES_UNKNOWN: &str = "framework.build.log.locales_unknown";
    pub const ORPHAN_GROUP_RIGHTS_PRUNED_BOOT: &str =
        "framework.build.log.orphan_group_rights_pruned_boot";
    pub const PROXIES_REFUSED: &str = "framework.build.log.proxies_refused";
    pub const PRUNE_FAILED: &str = "framework.build.log.prune_failed";
    pub const STATIC_FILES_ATTACHED: &str = "framework.build.log.static_files_attached";
    pub const TEMPLATES_FAILED_LOAD: &str = "framework.build.log.templates_failed_load";
    pub const TEMPLATES_LOADED: &str = "framework.build.log.templates_loaded";
    pub const URL_REGISTRY: &str = "framework.build.log.url_registry";
}
