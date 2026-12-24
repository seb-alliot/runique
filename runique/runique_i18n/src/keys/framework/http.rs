//! Keys of `framework.http`.
pub mod error {
    pub const CODE_400: &str = "framework.http.error.400";
    pub const CODE_404: &str = "framework.http.error.404";
    pub const CODE_413: &str = "framework.http.error.413";
    pub const CODE_429: &str = "framework.http.error.429";
    pub const CODE_500: &str = "framework.http.error.500";
    pub const CODE_503: &str = "framework.http.error.503";
    pub const CRITICAL_CONTACT: &str = "framework.http.error.critical_contact";
    pub const CRITICAL_TEXT: &str = "framework.http.error.critical_text";
    pub const CSRF_MISSING: &str = "framework.http.error.csrf_missing";
    pub const ENGINE_MISSING: &str = "framework.http.error.engine_missing";
    pub const SESSION_MISSING: &str = "framework.http.error.session_missing";
}
pub mod label {
    pub const CODE_400: &str = "framework.http.label.400";
    pub const CODE_404: &str = "framework.http.label.404";
    pub const CODE_413: &str = "framework.http.label.413";
    pub const CODE_429: &str = "framework.http.label.429";
    pub const CODE_500: &str = "framework.http.label.500";
    pub const CODE_503: &str = "framework.http.label.503";
    pub const BACK_HOME: &str = "framework.http.label.back_home";
    pub const CRITICAL: &str = "framework.http.label.critical";
}
pub mod log {
    pub const CSRF_JS_TAG_NOT_RENDERED: &str = "framework.http.log.csrf_js_tag_not_rendered";
    pub const FAILED_INITIALIZE_TEMPLATELOADER_DEVELOPMENT: &str =
        "framework.http.log.failed_initialize_templateloader_development";
    pub const PAGE_RENDERED: &str = "framework.http.log.page_rendered";
    pub const REQUEST_ANSWERED: &str = "framework.http.log.request_answered";
    pub const TERA_ERROR_SOURCE: &str = "framework.http.log.tera_error_source";
    pub const TERA_RENDERING_FAILED_DEVELOPMENT: &str =
        "framework.http.log.tera_rendering_failed_development";
}
