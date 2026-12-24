//! Keys of `framework.middleware`.
pub mod error {
    pub const BAD_REQUEST: &str = "framework.middleware.error.bad_request";
    pub const FORBIDDEN_REDIRECT: &str = "framework.middleware.error.forbidden_redirect";
    pub const SLOT_COLLISION: &str = "framework.middleware.error.slot_collision";
    pub const SUBPROCESS_HEADER_INVALID: &str =
        "framework.middleware.error.subprocess_header_invalid";
    pub const SUBPROCESS_HEADER_RESERVED: &str =
        "framework.middleware.error.subprocess_header_reserved";
    pub const SUBPROCESS_NOT_LOOPBACK: &str = "framework.middleware.error.subprocess_not_loopback";
}
pub mod label {
    pub const INVALID_HOST_HEADER: &str = "framework.middleware.label.invalid_host_header";
    pub const NO_HOST: &str = "framework.middleware.label.no_host";
}
pub mod log {
    pub const CORS_ACTIVE: &str = "framework.middleware.log.cors_active";
    pub const CORS_ORIGIN_REFUSED: &str = "framework.middleware.log.cors_origin_refused";
    pub const CSP_ACTIVE: &str = "framework.middleware.log.csp_active";
    pub const CSP_SOURCE_UNUSABLE: &str = "framework.middleware.log.csp_source_unusable";
    pub const HONEYPOT_FIELD_NAME_INSERT_INTO_SESSION: &str =
        "framework.middleware.log.honeypot_field_name_insert_into_session";
    pub const HOST_REJECTED_NO_HOST_HEADER_URI: &str =
        "framework.middleware.log.host_rejected_no_host_header_uri";
    pub const HOST_REJECTED_NOT_ALLOWLIST: &str =
        "framework.middleware.log.host_rejected_not_allowlist";
    pub const MIDDLEWARE_SLOT: &str = "framework.middleware.log.middleware_slot";
    pub const MIDDLEWARE_STACK: &str = "framework.middleware.log.middleware_stack";
    pub const OPEN_REDIRECT_BLOCKED: &str = "framework.middleware.log.open_redirect_blocked";
    pub const RATE_LIMITED: &str = "framework.middleware.log.rate_limited";
    pub const SUBPROCESS_BODY_TOO_LARGE: &str =
        "framework.middleware.log.subprocess_body_too_large";
    pub const SUBPROCESS_CSRF_HEADER_REQUIRED: &str =
        "framework.middleware.log.subprocess_csrf_header_required";
    pub const SUBPROCESS_EXITED: &str = "framework.middleware.log.subprocess_exited";
    pub const SUBPROCESS_GAVE_UP: &str = "framework.middleware.log.subprocess_gave_up";
    pub const SUBPROCESS_HEADERS_DROPPED: &str =
        "framework.middleware.log.subprocess_headers_dropped";
    pub const SUBPROCESS_KILLED_AT_STOP: &str =
        "framework.middleware.log.subprocess_killed_at_stop";
    pub const SUBPROCESS_NOT_OWNED: &str = "framework.middleware.log.subprocess_not_owned";
    pub const SUBPROCESS_RESTARTING: &str = "framework.middleware.log.subprocess_restarting";
    pub const SUBPROCESS_SPAWN_FAILED: &str = "framework.middleware.log.subprocess_spawn_failed";
    pub const SUBPROCESS_STARTED: &str = "framework.middleware.log.subprocess_started";
    pub const SUBPROCESS_TIMEOUT: &str = "framework.middleware.log.subprocess_timeout";
    pub const SUBPROCESS_UNREACHABLE: &str = "framework.middleware.log.subprocess_unreachable";
}
