//! Session lifecycle tracing.
use runique_i18n::keys;
use tracing::Level;

use crate::log::messages::messages;

const TARGET: &str = "runique::log::session";

/// Session lifecycle tracing.
#[derive(Debug, Clone, Default)]
pub struct SessionTracing {
    /// Session store traces: memory watermarks, large records, persistence.
    pub store: Option<Level>,
    /// Cleanup pass: anonymous sessions purged under memory pressure.
    pub cleanup: Option<Level>,
    /// Other-session invalidation during exclusive login.
    pub exclusive_login: Option<Level>,
}

impl SessionTracing {
    /// Creates a config with all session channels disabled.
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets the level for session-store events (memory watermarks, large records, persistence).
    #[must_use]
    pub fn store(mut self, level: Level) -> Self {
        self.store = Some(level);
        self
    }
    /// Sets the level for the cleanup pass (anonymous sessions purged under memory pressure).
    #[must_use]
    pub fn cleanup(mut self, level: Level) -> Self {
        self.cleanup = Some(level);
        self
    }
    /// Sets the level for other-session invalidation during exclusive login.
    #[must_use]
    pub fn exclusive_login(mut self, level: Level) -> Self {
        self.exclusive_login = Some(level);
        self
    }
    /// Enables every session channel at `Level::DEBUG`.
    pub fn dev(self) -> Self {
        self.store(Level::DEBUG)
            .cleanup(Level::DEBUG)
            .exclusive_login(Level::DEBUG)
    }
}

messages! {
    fn session_not_cleared_after_reset(?error) [session.store] => keys::framework::reset::log::CLEAR_SESSION_AFTER_RESET;
    fn signed_in_duration_set_twice() [WARN] => keys::framework::session::log::AUTH_SESSION_TTL_SET_RACED_BUILD;
    fn signed_in_duration_already_set(existing, attempted) [WARN] => keys::framework::session::log::AUTH_SESSION_TTL_ALREADY_SET_DIFFERENT;
    fn account_not_read(?error) [session.store] => keys::framework::session::log::READ_ACCOUNT;
    fn session_id_unavailable(%&user_id) [WARN] => keys::framework::session::log::SESSION_ID_UNAVAILABLE;
    fn session_not_saved(?error) [session.store or WARN] => keys::framework::session::log::PERSIST_TO_DB;
    fn other_sessions_not_closed(?error) [session.exclusive_login or WARN] => keys::framework::session::log::INVALIDATE_OTHERS_EXCLUSIVE;
    fn refused_login_row_not_deleted(?error) [session.store or WARN] => keys::framework::session::log::DELETE_REFUSED_EXCLUSIVE_ROW;
    fn refused_login_not_closed(?error) [session.store or WARN] => keys::framework::session::log::CLOSE_REFUSED_EXCLUSIVE;
    fn session_id_not_renewed(?error) [session.store or WARN] => keys::framework::session::log::CYCLE_SESSION_ID;
    fn version_not_read(?error) [session.store] => keys::framework::session::log::READ_VERSION;
    fn data_not_serialized(?error) [session.store] => keys::framework::session::log::SERIALIZE_FOR_BACKUP;
    fn backup_not_written({error}) [session.store or WARN] => keys::framework::session::log::SESSION_DB_BACKUP_WRITE_FAILED;
    fn backup_not_updated({error}) [session.store or WARN] => keys::framework::session::log::SESSION_DB_BACKUP_UPDATE_FAILED;
    fn cleanup_failed({error}) [session.cleanup] => keys::framework::session::log::SESSION_CLEANUP_ERROR;
    fn high_watermark_reached({freed}, {freed_signed_in}) [session.store] => keys::framework::session::log::HIGH_WATERMARK_BYTES_FREED_EMERGENCY;
    fn low_watermark_reached({freed}) [session.store] => keys::framework::session::log::LOW_WATERMARK_BYTES_FREED_EXPIRED_ANONYMOUS;
    fn store_full({size}) [session.store] => keys::framework::session::log::SESSION_STORE_SATURATED_BYTES_NEW_SESSION;
    fn large_record({size}) [session.store] => keys::framework::session::log::LARGE_SESSION_RECORD_BYTES_AVOID_STORING;
    fn other_sessions_closed(%&user_id, {freed}, {&account}) [session.exclusive_login] => keys::framework::session::log::EXCLUSIVE_LOGIN_SESSION_S_INVALIDATED_USER;
    fn other_rows_not_deleted(?error) [session.exclusive_login] => keys::framework::session::log::INVALIDATE_OTHERS_EXCLUSIVE;
    fn user_not_decoded_from_memory(?error) [session.store] => keys::framework::session::log::DECODE_USER_MEMORY;
    fn validity_check_failed({error}) [session.store] => keys::framework::session::log::SESSION_DB_VALIDITY_CHECK_FAILED_MEMORY;
    fn user_not_decoded_from_database(?error) [session.store] => keys::framework::session::log::DECODE_USER_DB;
    fn load_from_database_failed({error}) [session.store] => keys::framework::session::log::SESSION_DB_FALLBACK_LOAD_FAILED_COOKIE;
    fn delete_from_database_failed({error}) [session.store] => keys::framework::session::log::DELETE_SESSION_DB_FAILED;
    fn stored_data_not_decrypted() [session.store] => keys::framework::session::log::STORED_SESSION_DATA_COULD_NOT_DECRYPTED;
    fn flash_not_read(?error) [session.store] => keys::framework::session::log::READ_FLASH;
    fn flash_not_kept(?error) [session.store] => keys::framework::session::log::FLASH_INSERT;
    fn flash_not_removed(?error) [session.store] => keys::framework::session::log::FLASH_REMOVE;
    fn inactive_account_session_not_closed(?error) [session.store or WARN] => keys::framework::session::log::CLOSE_SESSION_INACTIVE_ACCOUNT;
    fn user_not_decoded_for_backup(?error) [session.store] => keys::framework::session::log::DECODE_USER_FOR_BACKUP;
    fn user_not_decoded_for_invalidation(?error) [session.store] => keys::framework::session::log::DECODE_USER_FOR_INVALIDATE;
    fn user_not_decoded_at_exclusive_login(?error) [session.store] => keys::framework::session::log::DECODE_USER_EXCLUSIVE_CHECK;
    fn other_user_not_decoded(?error) [session.store] => keys::framework::session::log::DECODE_OTHER_USER_EXCLUSIVE_SWEEP;
}

#[cfg(feature = "admin")]
messages! {
    fn blocked_account_session_not_closed(?error) [session.store or WARN] => keys::framework::session::log::CLOSE_SESSION_CANNOT_SIGN_IN;
}
