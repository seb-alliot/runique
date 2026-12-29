//! Keys of `framework.session`.
pub mod error {
    pub const CREATE_EMPTY_COOKIE: &str = "framework.session.error.create_empty_cookie";
    pub const ENCRYPT_FAILED: &str = "framework.session.error.encrypt_failed";
    pub const STORE_CAPACITY_EXCEEDED: &str = "framework.session.error.store_capacity_exceeded";
    pub const UPSERT_EMPTY_COOKIE: &str = "framework.session.error.upsert_empty_cookie";
}
pub mod log {
    pub const AUTH_SESSION_TTL_ALREADY_SET_DIFFERENT: &str =
        "framework.session.log.auth_session_ttl_already_set_different";
    pub const AUTH_SESSION_TTL_SET_RACED_BUILD: &str =
        "framework.session.log.auth_session_ttl_set_raced_build";
    pub const CLOSE_REFUSED_EXCLUSIVE: &str = "framework.session.log.close_refused_exclusive";
    pub const CLOSE_SESSION_CANNOT_SIGN_IN: &str =
        "framework.session.log.close_session_cannot_sign_in";
    pub const CLOSE_SESSION_INACTIVE_ACCOUNT: &str =
        "framework.session.log.close_session_inactive_account";
    pub const CYCLE_SESSION_ID: &str = "framework.session.log.cycle_session_id";
    pub const DECODE_OTHER_USER_EXCLUSIVE_SWEEP: &str =
        "framework.session.log.decode_other_user_exclusive_sweep";
    pub const DECODE_USER_DB: &str = "framework.session.log.decode_user_db";
    pub const DECODE_USER_EXCLUSIVE_CHECK: &str =
        "framework.session.log.decode_user_exclusive_check";
    pub const DECODE_USER_FOR_BACKUP: &str = "framework.session.log.decode_user_for_backup";
    pub const DECODE_USER_FOR_INVALIDATE: &str = "framework.session.log.decode_user_for_invalidate";
    pub const DECODE_USER_MEMORY: &str = "framework.session.log.decode_user_memory";
    pub const DELETE_REFUSED_EXCLUSIVE_ROW: &str =
        "framework.session.log.delete_refused_exclusive_row";
    pub const DELETE_SESSION_DB_FAILED: &str = "framework.session.log.delete_session_db_failed";
    pub const EXCLUSIVE_LOGIN_SESSION_S_INVALIDATED_USER: &str =
        "framework.session.log.exclusive_login_session_s_invalidated_user";
    pub const FLASH_INSERT: &str = "framework.session.log.flash_insert";
    pub const FLASH_REMOVE: &str = "framework.session.log.flash_remove";
    pub const HIGH_WATERMARK_BYTES_FREED_EMERGENCY: &str =
        "framework.session.log.high_watermark_bytes_freed_emergency";
    pub const INVALIDATE_OTHERS_EXCLUSIVE: &str =
        "framework.session.log.invalidate_others_exclusive";
    pub const LARGE_SESSION_RECORD_BYTES_AVOID_STORING: &str =
        "framework.session.log.large_session_record_bytes_avoid_storing";
    pub const LOW_WATERMARK_BYTES_FREED_EXPIRED_ANONYMOUS: &str =
        "framework.session.log.low_watermark_bytes_freed_expired_anonymous";
    pub const PERSIST_TO_DB: &str = "framework.session.log.persist_to_db";
    pub const READ_ACCOUNT: &str = "framework.session.log.read_account";
    pub const READ_FLASH: &str = "framework.session.log.read_flash";
    pub const READ_VERSION: &str = "framework.session.log.read_version";
    pub const SERIALIZE_FOR_BACKUP: &str = "framework.session.log.serialize_for_backup";
    pub const SESSION_CLEANUP_ERROR: &str = "framework.session.log.session_cleanup_error";
    pub const SESSION_DB_BACKUP_UPDATE_FAILED: &str =
        "framework.session.log.session_db_backup_update_failed";
    pub const SESSION_DB_BACKUP_WRITE_FAILED: &str =
        "framework.session.log.session_db_backup_write_failed";
    pub const SESSION_DB_FALLBACK_LOAD_FAILED_COOKIE: &str =
        "framework.session.log.session_db_fallback_load_failed_cookie";
    pub const SESSION_DB_VALIDITY_CHECK_FAILED_MEMORY: &str =
        "framework.session.log.session_db_validity_check_failed_memory";
    pub const SESSION_ID_UNAVAILABLE: &str = "framework.session.log.session_id_unavailable";
    pub const SESSION_STORE_SATURATED_BYTES_NEW_SESSION: &str =
        "framework.session.log.session_store_saturated_bytes_new_session";
    pub const STORED_SESSION_DATA_COULD_NOT_DECRYPTED: &str =
        "framework.session.log.stored_session_data_could_not_decrypted";
}
