//! Keys of `cli.superuser`.
pub mod error {
    pub const ACCOUNT_NOT_READ_BACK: &str = "cli.superuser.error.account_not_read_back";
    pub const EMAIL_INVALID: &str = "cli.superuser.error.email_invalid";
    pub const EMAIL_TAKEN: &str = "cli.superuser.error.email_taken";
    pub const HASHING_FAILED: &str = "cli.superuser.error.hashing_failed";
    pub const INVALID_PATH: &str = "cli.superuser.error.invalid_path";
    pub const NO_ANSWER: &str = "cli.superuser.error.no_answer";
    pub const PASSWORD_MISMATCH: &str = "cli.superuser.error.password_mismatch";
    pub const PASSWORD_TOO_SHORT: &str = "cli.superuser.error.password_too_short";
    pub const PASSWORD_WEAK: &str = "cli.superuser.error.password_weak";
    pub const PROVIDER_EXIT_CODE: &str = "cli.superuser.error.provider_exit_code";
    pub const PROVIDER_LAUNCH_FAILED: &str = "cli.superuser.error.provider_launch_failed";
    pub const PROVIDER_NOT_A_FILE: &str = "cli.superuser.error.provider_not_a_file";
    pub const PROVIDER_NOT_FOUND: &str = "cli.superuser.error.provider_not_found";
    pub const PROVIDER_OUTPUT_EMPTY: &str = "cli.superuser.error.provider_output_empty";
    pub const PROVIDER_OUTPUT_INVALID: &str = "cli.superuser.error.provider_output_invalid";
    pub const PROVIDER_STDIN_FAILED: &str = "cli.superuser.error.provider_stdin_failed";
    pub const PROVIDER_SYMLINK: &str = "cli.superuser.error.provider_symlink";
    pub const PROVIDER_TIMEOUT: &str = "cli.superuser.error.provider_timeout";
    pub const PROVIDER_WAIT_FAILED: &str = "cli.superuser.error.provider_wait_failed";
    pub const USERNAME_EMPTY: &str = "cli.superuser.error.username_empty";
    pub const USERNAME_TAKEN: &str = "cli.superuser.error.username_taken";
}
pub mod info {
    pub const EMAIL_LINE: &str = "cli.superuser.info.email_line";
    pub const ID_LINE: &str = "cli.superuser.info.id_line";
    pub const REVIEW_ACTION: &str = "cli.superuser.info.review_action";
    pub const REVIEW_ALGO: &str = "cli.superuser.info.review_algo";
    pub const REVIEW_EMAIL: &str = "cli.superuser.info.review_email";
    pub const REVIEW_PASSWORD: &str = "cli.superuser.info.review_password";
    pub const REVIEW_USERNAME: &str = "cli.superuser.info.review_username";
    pub const SUCCESS: &str = "cli.superuser.info.success";
    pub const USERNAME_LINE: &str = "cli.superuser.info.username_line";
}
pub mod label {
    pub const ALGO_ARGON2: &str = "cli.superuser.label.algo_argon2";
    pub const ALGO_BCRYPT: &str = "cli.superuser.label.algo_bcrypt";
    pub const ALGO_CUSTOM: &str = "cli.superuser.label.algo_custom";
    pub const ALGO_CUSTOM_WITH_PATH: &str = "cli.superuser.label.algo_custom_with_path";
    pub const ALGO_PROMPT: &str = "cli.superuser.label.algo_prompt";
    pub const ALGO_SCRYPT: &str = "cli.superuser.label.algo_scrypt";
    pub const CHANGE_ALGO: &str = "cli.superuser.label.change_algo";
    pub const CONFIRM_CREATE: &str = "cli.superuser.label.confirm_create";
    pub const CONFIRM_PROMPT: &str = "cli.superuser.label.confirm_prompt";
    pub const EMAIL_PROMPT: &str = "cli.superuser.label.email_prompt";
    pub const MODIFY_PASSWORD: &str = "cli.superuser.label.modify_password";
    pub const PASSWORD_PROMPT: &str = "cli.superuser.label.password_prompt";
    pub const PROVIDER_PATH: &str = "cli.superuser.label.provider_path";
    pub const TITLE: &str = "cli.superuser.label.title";
    pub const USERNAME_PROMPT: &str = "cli.superuser.label.username_prompt";
}
