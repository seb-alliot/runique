//! Keys of `framework.csrf`.
pub mod error {
    pub const CROSS_SITE: &str = "framework.csrf.error.cross_site";
    pub const ESCAPE_FIELD_FAILED: &str = "framework.csrf.error.escape_field_failed";
    pub const ESCAPE_TOKEN_FAILED: &str = "framework.csrf.error.escape_token_failed";
    pub const INVALID: &str = "framework.csrf.error.invalid";
    pub const INVALID_BASE64: &str = "framework.csrf.error.invalid_base64";
    pub const INVALID_HEX_TOKEN: &str = "framework.csrf.error.invalid_hex_token";
    pub const INVALID_OR_MISSING: &str = "framework.csrf.error.invalid_or_missing";
    pub const INVALID_TOKEN_LENGTH: &str = "framework.csrf.error.invalid_token_length";
    pub const MISSING: &str = "framework.csrf.error.missing";
    pub const REQUIRED: &str = "framework.csrf.error.required";
    pub const SESSION_WRITE: &str = "framework.csrf.error.session_write";
}
pub mod log {
    pub const KEEP_TOKEN: &str = "framework.csrf.log.keep_token";
    pub const READ_ACCOUNT: &str = "framework.csrf.log.read_account";
    pub const READ_TOKEN: &str = "framework.csrf.log.read_token";
    pub const REASON_ADMIN_LOGIN_MISMATCH: &str = "framework.csrf.log.reason_admin_login_mismatch";
    pub const REASON_ADMIN_LOGIN_MISSING: &str = "framework.csrf.log.reason_admin_login_missing";
    pub const REASON_ADMIN_LOGOUT: &str = "framework.csrf.log.reason_admin_logout";
    pub const REASON_CROSS_SITE: &str = "framework.csrf.log.reason_cross_site";
    pub const REASON_FORM_MISMATCH: &str = "framework.csrf.log.reason_form_mismatch";
    pub const REASON_FORM_MISSING: &str = "framework.csrf.log.reason_form_missing";
    pub const REASON_HEADER_INVALID: &str = "framework.csrf.log.reason_header_invalid";
    pub const REASON_NOT_A_FORM: &str = "framework.csrf.log.reason_not_a_form";
    pub const REASON_UPLOAD: &str = "framework.csrf.log.reason_upload";
    pub const REFUSED: &str = "framework.csrf.log.refused";
    pub const SET_VALUE: &str = "framework.csrf.log.set_value";
    pub const TOKEN_DROPPED: &str = "framework.csrf.log.token_dropped";
    pub const TOKEN_NEW: &str = "framework.csrf.log.token_new";
    pub const WRITE_TOKEN: &str = "framework.csrf.log.write_token";
}
