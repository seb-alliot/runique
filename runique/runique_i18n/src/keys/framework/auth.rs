//! Keys of `framework.auth`.
pub mod error {
    pub const LOGIN_CANNOT_SIGN_IN: &str = "framework.auth.error.login_cannot_sign_in";
    pub const LOGIN_SESSION_FAILED: &str = "framework.auth.error.login_session_failed";
    pub const USER_NOT_FOUND: &str = "framework.auth.error.user_not_found";
}
pub mod label {
    pub const LOADING_GROUPS: &str = "framework.auth.label.loading_groups";
    pub const LOADING_RIGHTS: &str = "framework.auth.label.loading_rights";
}
pub mod log {
    pub const ACCOUNT_NOT_READ: &str = "framework.auth.log.account_not_read";
    pub const ADMIN_ACCOUNT_NOT_READ: &str = "framework.auth.log.admin_account_not_read";
    pub const ADMIN_ACTION_REFUSED: &str = "framework.auth.log.admin_action_refused";
    pub const ADMIN_GATE_LOOKUP_FAILED_ACTION_REFUSED: &str =
        "framework.auth.log.admin_gate_lookup_failed_action_refused";
    pub const ADMIN_WRITE_REFUSED_DATABASE: &str =
        "framework.auth.log.admin_write_refused_database";
    pub const DELETE_BLOCKED_FOREIGN_KEY: &str = "framework.auth.log.delete_blocked_foreign_key";
    pub const DUMMY_HASH_FAILED: &str = "framework.auth.log.dummy_hash_failed";
    pub const FAILED_NO_RIGHTS_GRANTED_REQUEST: &str =
        "framework.auth.log.failed_no_rights_granted_request";
    pub const FIND_USER_BY_EMAIL: &str = "framework.auth.log.find_user_by_email";
    pub const FIND_USER_BY_ID: &str = "framework.auth.log.find_user_by_id";
    pub const FIND_USER_BY_USERNAME: &str = "framework.auth.log.find_user_by_username";
    pub const GROUP_TRANSFER_REFUSED_RANKED_MEMBERS_ADMIN: &str =
        "framework.auth.log.group_transfer_refused_ranked_members_admin";
    pub const GROUP_TRANSFER_REFUSED_UNSUITABLE_RECEIVER: &str =
        "framework.auth.log.group_transfer_refused_unsuitable_receiver";
    pub const HASH_FAILED: &str = "framework.auth.log.hash_failed";
    pub const LOADING_ACCOUNT_RIGHTS_FAILED_NO_RIGHTS: &str =
        "framework.auth.log.loading_account_rights_failed_no_rights";
    pub const LOGIN: &str = "framework.auth.log.login";
    pub const PASSWORD_INIT_CALLED_MULTIPLE_TIMES_INITIAL: &str =
        "framework.auth.log.password_init_called_multiple_times_initial";
    pub const PASSWORD_REHASH_FAILED: &str = "framework.auth.log.password_rehash_failed";
    pub const REFUSED_ACCOUNT_STILL_ANSWERS_GROUPS: &str =
        "framework.auth.log.refused_account_still_answers_groups";
    pub const SAVING_REHASHED_PASSWORD_FAILED: &str =
        "framework.auth.log.saving_rehashed_password_failed";
}
