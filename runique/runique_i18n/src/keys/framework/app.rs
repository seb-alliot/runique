//! Keys of `framework.app`.
pub mod error {
    pub const APP_ERROR: &str = "framework.app.error.AppError";
    pub const ACCESS_DENIED: &str = "framework.app.error.access_denied";
    pub const BUILD: &str = "framework.app.error.build";
    pub const CUSTOM: &str = "framework.app.error.custom";
    pub const DATABASE: &str = "framework.app.error.database";
    pub const FORBIDDEN: &str = "framework.app.error.forbidden";
    pub const INTERNAL: &str = "framework.app.error.internal";
    pub const INTERNAL_OCCURRED: &str = "framework.app.error.internal_occurred";
    pub const INVALID_QUERY: &str = "framework.app.error.invalid_query";
    pub const IO: &str = "framework.app.error.io";
    pub const NOT_FOUND: &str = "framework.app.error.not_found";
    pub const PATH_NOT_FOUND: &str = "framework.app.error.path_not_found";
    pub const ROUTE_MISSING_PARAMETER: &str = "framework.app.error.route_missing_parameter";
    pub const ROUTE_NOT_FOUND: &str = "framework.app.error.route_not_found";
    pub const ROUTE_UNKNOWN_PARAMETER: &str = "framework.app.error.route_unknown_parameter";
    pub const SOURCE: &str = "framework.app.error.source";
    pub const TEMPLATE: &str = "framework.app.error.template";
    pub const VALIDATION: &str = "framework.app.error.validation";
}
pub mod label {
    pub const BAD_REQUEST: &str = "framework.app.label.bad_request";
    pub const INTERNAL: &str = "framework.app.label.internal";
    pub const NOT_FOUND: &str = "framework.app.label.not_found";
    pub const TEMPLATE_IN: &str = "framework.app.label.template_in";
}
pub mod log {
    pub const NOT_A_NUMBER_USING_DEFAULT: &str = "framework.app.log.not_a_number_using_default";
    pub const NOT_YES_NO_VALUE_USING_DEFAULT: &str =
        "framework.app.log.not_yes_no_value_using_default";
    pub const RUNIQUE_WARNING_RUNIQUE_ENV_NEITHER_DEV: &str =
        "framework.app.log.runique_warning_runique_env_neither_dev";
}
