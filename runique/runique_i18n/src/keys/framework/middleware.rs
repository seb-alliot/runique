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
pub mod log {
    pub const CAPTCHA_NOT_DRAWN: &str = "framework.middleware.log.captcha_not_drawn";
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
}
