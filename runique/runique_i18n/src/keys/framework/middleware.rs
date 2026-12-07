//! Keys of `framework.middleware`.
pub mod error {
    pub const BAD_REQUEST: &str = "framework.middleware.error.bad_request";
    pub const FORBIDDEN_REDIRECT: &str = "framework.middleware.error.forbidden_redirect";
    pub const PROXY_NOT_LOOPBACK: &str = "framework.middleware.error.proxy_not_loopback";
    pub const SLOT_COLLISION: &str = "framework.middleware.error.slot_collision";
}
pub mod label {
    pub const INVALID_HOST_HEADER: &str = "framework.middleware.label.invalid_host_header";
    pub const NO_HOST: &str = "framework.middleware.label.no_host";
}
pub mod log {
    pub const HONEYPOT_FIELD_NAME_INSERT_INTO_SESSION: &str =
        "framework.middleware.log.honeypot_field_name_insert_into_session";
    pub const HOST_REJECTED_NO_HOST_HEADER_URI: &str =
        "framework.middleware.log.host_rejected_no_host_header_uri";
    pub const HOST_REJECTED_NOT_ALLOWLIST: &str =
        "framework.middleware.log.host_rejected_not_allowlist";
    pub const MIDDLEWARE_SLOT: &str = "framework.middleware.log.middleware_slot";
    pub const MIDDLEWARE_STACK: &str = "framework.middleware.log.middleware_stack";
    pub const OPEN_REDIRECT_BLOCKED: &str = "framework.middleware.log.open_redirect_blocked";
    pub const PROXY_BODY_TOO_LARGE: &str = "framework.middleware.log.proxy_body_too_large";
    pub const PROXY_CSRF_HEADER_REQUIRED: &str =
        "framework.middleware.log.proxy_csrf_header_required";
    pub const PROXY_EXITED: &str = "framework.middleware.log.proxy_exited";
    pub const PROXY_GAVE_UP: &str = "framework.middleware.log.proxy_gave_up";
    pub const PROXY_KILLED_AT_STOP: &str = "framework.middleware.log.proxy_killed_at_stop";
    pub const PROXY_RESTARTING: &str = "framework.middleware.log.proxy_restarting";
    pub const PROXY_SPAWN_FAILED: &str = "framework.middleware.log.proxy_spawn_failed";
    pub const PROXY_TIMEOUT: &str = "framework.middleware.log.proxy_timeout";
    pub const PROXY_UNREACHABLE: &str = "framework.middleware.log.proxy_unreachable";
    pub const PROXY_NOT_OWNED: &str = "framework.middleware.log.proxy_not_owned";
    pub const RATE_LIMITED: &str = "framework.middleware.log.rate_limited";
}
