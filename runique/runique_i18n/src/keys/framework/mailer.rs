//! Keys of `framework.mailer`.
pub mod error {
    pub const BUILD_FAILED: &str = "framework.mailer.error.build_failed";
    pub const INVALID_RECIPIENT: &str = "framework.mailer.error.invalid_recipient";
    pub const INVALID_REPLY_TO: &str = "framework.mailer.error.invalid_reply_to";
    pub const INVALID_SENDER: &str = "framework.mailer.error.invalid_sender";
    pub const NO_CONTENT: &str = "framework.mailer.error.no_content";
    pub const NOT_CONFIGURED: &str = "framework.mailer.error.not_configured";
    pub const SEND_FAILED: &str = "framework.mailer.error.send_failed";
    pub const SMTP_CONNECTION: &str = "framework.mailer.error.smtp_connection";
    pub const SUBJECT_LINE_BREAK: &str = "framework.mailer.error.subject_line_break";
    pub const TEMPLATE: &str = "framework.mailer.error.template";
}
pub mod label {
    pub const NO_CONTENT: &str = "framework.mailer.label.no_content";
    pub const PREVIEW_FROM: &str = "framework.mailer.label.preview_from";
    pub const PREVIEW_REPLY_TO: &str = "framework.mailer.label.preview_reply_to";
    pub const PREVIEW_SUBJECT: &str = "framework.mailer.label.preview_subject";
    pub const PREVIEW_TO: &str = "framework.mailer.label.preview_to";
}
pub mod log {
    pub const INIT_TWICE: &str = "framework.mailer.log.init_twice";
    pub const SEND: &str = "framework.mailer.log.send";
    pub const SEND_ERROR: &str = "framework.mailer.log.send_error";
    pub const SEND_MAILER_NOT_CONFIGURED: &str = "framework.mailer.log.send_mailer_not_configured";
}
