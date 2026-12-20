//! Keys of `framework.reset`.
pub mod error {
    pub const EMAIL_MISMATCH: &str = "framework.reset.error.email_mismatch";
    pub const INVALID_OR_EXPIRED: &str = "framework.reset.error.invalid_or_expired";
    pub const LINK_ACCOUNT_BLOCKED: &str = "framework.reset.error.link_account_blocked";
    pub const LINK_NO_MAILER: &str = "framework.reset.error.link_no_mailer";
    pub const LINK_RENDER_FAILED: &str = "framework.reset.error.link_render_failed";
    pub const LINK_SEND_FAILED: &str = "framework.reset.error.link_send_failed";
    pub const LINK_TOKEN_FAILED: &str = "framework.reset.error.link_token_failed";
    pub const PASSWORD_MAX_LENGTH: &str = "framework.reset.error.password_max_length";
    pub const PASSWORD_MIN_LENGTH: &str = "framework.reset.error.password_min_length";
    pub const PASSWORD_MISMATCH: &str = "framework.reset.error.password_mismatch";
    pub const PASSWORD_WEAK: &str = "framework.reset.error.password_weak";
    pub const UNAVAILABLE: &str = "framework.reset.error.unavailable";
}
pub mod info {
    pub const CHECK_INBOX: &str = "framework.reset.info.check_inbox";
}
pub mod label {
    pub const BLOCKED_BODY: &str = "framework.reset.label.blocked_body";
    pub const BLOCKED_SUBJECT: &str = "framework.reset.label.blocked_subject";
    pub const CONFIRM_LABEL: &str = "framework.reset.label.confirm_label";
    pub const EMAIL_BODY: &str = "framework.reset.label.email_body";
    pub const EMAIL_LABEL: &str = "framework.reset.label.email_label";
    pub const EMAIL_SUBJECT: &str = "framework.reset.label.email_subject";
    pub const FORGOT_TITLE: &str = "framework.reset.label.forgot_title";
    pub const NEW_PASSWORD_LABEL: &str = "framework.reset.label.new_password_label";
    pub const RESET_TITLE: &str = "framework.reset.label.reset_title";
    pub const SUCCESS_TITLE: &str = "framework.reset.label.success_title";
}
pub mod log {
    pub const BLOCKED_EMAIL_SEND: &str = "framework.reset.log.blocked_email_send";
    pub const CLEAR_SESSION_AFTER_RESET: &str = "framework.reset.log.clear_session_after_reset";
    pub const PASSWORD_RESET_ASKED_BUT_NO_MAILER: &str =
        "framework.reset.log.password_reset_asked_but_no_mailer";
    pub const PASSWORD_RESET_DB_ERROR: &str = "framework.reset.log.password_reset_db_error";
    pub const PASSWORD_RESET_OK: &str = "framework.reset.log.password_reset_ok";
    pub const PASSWORD_RESET_ROLLBACK_FAILED: &str =
        "framework.reset.log.password_reset_rollback_failed";
    pub const RESET_EMAIL_SENT: &str = "framework.reset.log.reset_email_sent";
    pub const RESET_LINK_NOT_SENT: &str = "framework.reset.log.reset_link_not_sent";
    pub const RESET_TOKEN_CLEANUP_FAILED: &str = "framework.reset.log.reset_token_cleanup_failed";
    pub const RESET_TOKEN_CONSUMPTION_COMMIT_FAILED: &str =
        "framework.reset.log.reset_token_consumption_commit_failed";
    pub const RESET_TOKEN_CONSUMPTION_COULD_NOT_BEGIN: &str =
        "framework.reset.log.reset_token_consumption_could_not_begin";
    pub const RESET_TOKEN_CONSUMPTION_FAILED: &str =
        "framework.reset.log.reset_token_consumption_failed";
    pub const RESET_TOKEN_CONSUMPTION_ROLLBACK_FAILED: &str =
        "framework.reset.log.reset_token_consumption_rollback_failed";
    pub const RESET_TOKEN_INVALID_EXPIRED: &str = "framework.reset.log.reset_token_invalid_expired";
}
