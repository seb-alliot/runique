//! Auth tracing: session lifecycle + password events.
use runique_i18n::keys;

use super::channels::channels;
use crate::log::messages::messages;

const TARGET: &str = "runique::log::auth";

channels! {
    /// Auth tracing.
    AuthTracing {
        /// User login: session creation, group loading, DB persistence, exclusive flag.
        login: Useful,
        /// Password reset flow: token generated, email sent, token validated/consumed, password updated.
        reset: Useful,
        /// Warns if `password_init()` is called multiple times.
        password_init: Useful,
    }
}

messages! {
    fn account_still_answers_for_groups() [INFO] => keys::framework::auth::log::REFUSED_ACCOUNT_STILL_ANSWERS_GROUPS;
    fn gate_lookup_failed(%error) [WARN] => keys::framework::auth::log::ADMIN_GATE_LOOKUP_FAILED_ACTION_REFUSED;
    fn admin_action_refused(?reason) [INFO] => keys::framework::auth::log::ADMIN_ACTION_REFUSED;
    fn write_refused_by_database(%error) [WARN] => keys::framework::auth::log::ADMIN_WRITE_REFUSED_DATABASE;
    fn delete_blocked_by_foreign_key(%error) [WARN] => keys::framework::auth::log::DELETE_BLOCKED_FOREIGN_KEY;
    fn password_reset_without_mailer() [WARN] => keys::framework::reset::log::PASSWORD_RESET_ASKED_BUT_NO_MAILER;
    fn blocked_email_not_sent(?error) [auth.reset or WARN] => keys::framework::reset::log::BLOCKED_EMAIL_SEND;
    fn reset_email_sent(%email) [auth.reset] => keys::framework::reset::log::RESET_EMAIL_SENT;
    fn reset_link_not_sent(%error) [WARN] => keys::framework::reset::log::RESET_LINK_NOT_SENT;
    fn reset_token_invalid_expired() [auth.reset] => keys::framework::reset::log::RESET_TOKEN_INVALID_EXPIRED;
    fn password_reset(%email) [auth.reset] => keys::framework::reset::log::PASSWORD_RESET_OK;
    fn password_hash_failed(%error) [auth.reset] => keys::framework::auth::log::HASH_FAILED;
    fn password_reset_db_error(%email, %error) [auth.reset] => keys::framework::reset::log::PASSWORD_RESET_DB_ERROR;
    fn password_reset_rollback_failed(%error) [ERROR] => keys::framework::reset::log::PASSWORD_RESET_ROLLBACK_FAILED;
    fn account_rights_not_loaded(%&user_id, %error) [ERROR] => keys::framework::auth::log::LOADING_ACCOUNT_RIGHTS_FAILED_NO_RIGHTS;
    fn reset_token_cleanup_failed(%&user_id, %error) [WARN] => keys::framework::reset::log::RESET_TOKEN_CLEANUP_FAILED;
    fn reset_token_consumption_could_not_begin(%error) [WARN] => keys::framework::reset::log::RESET_TOKEN_CONSUMPTION_COULD_NOT_BEGIN;
    fn reset_token_consumption_rollback_failed(%error) [ERROR] => keys::framework::reset::log::RESET_TOKEN_CONSUMPTION_ROLLBACK_FAILED;
    fn reset_token_consumption_failed(%error) [WARN] => keys::framework::reset::log::RESET_TOKEN_CONSUMPTION_FAILED;
    fn reset_token_consumption_commit_failed(%error) [WARN] => keys::framework::reset::log::RESET_TOKEN_CONSUMPTION_COMMIT_FAILED;
    fn signed_in(%&user_id, %username, is_superuser, ?exclusive, db_persist) [auth.login] => keys::framework::auth::log::LOGIN;
    fn password_rehash_failed(%&user_id, %error) [ERROR] => keys::framework::auth::log::PASSWORD_REHASH_FAILED;
    fn rehashed_password_not_saved(%&user_id, %error) [ERROR] => keys::framework::auth::log::SAVING_REHASHED_PASSWORD_FAILED;
    fn account_not_read(%&user_id, %error) [WARN] => keys::framework::auth::log::ACCOUNT_NOT_READ;
    fn dummy_hash_failed(%error) [ERROR] => keys::framework::auth::log::DUMMY_HASH_FAILED;
    fn password_init_called_again() [auth.password_init] => keys::framework::auth::log::PASSWORD_INIT_CALLED_MULTIPLE_TIMES_INITIAL;
    fn rights_not_loaded(%&user_id, %error, {subject}) [ERROR] => keys::framework::auth::log::FAILED_NO_RIGHTS_GRANTED_REQUEST;
}

#[cfg(feature = "admin")]
messages! {
    fn group_transfer_refused_receiver(cause) [INFO] => keys::framework::auth::log::GROUP_TRANSFER_REFUSED_UNSUITABLE_RECEIVER;
    fn group_transfer_refused_members() [INFO] => keys::framework::auth::log::GROUP_TRANSFER_REFUSED_RANKED_MEMBERS_ADMIN;
}
