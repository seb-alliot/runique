//! In-memory session store with automatic cleanup and watermarks to prevent leaks.
use std::{
    cell::Cell,
    collections::HashMap,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering},
    },
};

use async_trait::async_trait;
#[cfg(feature = "orm")]
use chrono::{DateTime, NaiveDateTime, Utc};
use serde_json::Value;
use tokio::time::Duration;
use tower_sessions::{
    SessionStore,
    cookie::time::OffsetDateTime,
    session::{Id, Record},
    session_store::{self, ExpiredDeletion},
};
#[cfg(feature = "orm")]
use tracing::Level;

use super::freed_memory;
#[cfg(feature = "orm")]
use super::session_db::RuniqueSessionStore;
use crate::{auth::constants::SESSION_USER_ID_KEY, log::TraceResult, schema::pk::Pk};

// ═══════════════════════════════════════════════════════════════
// Constants
// ═══════════════════════════════════════════════════════════════

/// Triggers proactive cleanup of expired anonymous sessions.
const LOW_WATERMARK_DEFAULT: usize = 128 * 1024 * 1024; // 128 MB

/// Triggers synchronous emergency cleanup + refuses new sessions if insufficient.
const HIGH_WATERMARK_DEFAULT: usize = 256 * 1024 * 1024; // 256 MB

/// Alerts in logs if a session record exceeds this size.
const MAX_SESSION_RECORD_SIZE: usize = 50 * 1024; // 50 KB

/// What a stored record takes besides its data: its entry in the store, its
/// id, its expiry and the map that holds its data.
const STORED_RECORD_SIZE: usize = 320;

/// What each value of a record takes besides its text: its entry in the
/// record's map and the two allocations of its key and its value.
const DATA_ENTRY_SIZE: usize = 150;

/// An emergency purge that freed nothing isn't tried again before this long:
/// the requests in between are refused without reading the store.
const FUTILE_PURGE_PAUSE_MS: i64 = 1_000;

/// A shard gives its table back once it holds this many times fewer
/// sessions than it has room for.
const SHRINK_RATIO: usize = 4;

/// A purge that freed at least this much asks the allocator to give the
/// memory back to the system; a smaller one isn't worth the walk of its heap.
const RETURN_MEMORY_FLOOR: usize = 16 * 1024 * 1024;

/// Below this capacity a shard keeps its table: there is nothing to gain.
const SHRINK_FLOOR: usize = 1_024;

/// Locks the sessions are split over. Two requests only wait for each other
/// when their sessions fall under the same one.
const SHARDS: usize = 64;

// ═══════════════════════════════════════════════════════════════
// Internal helpers
// ═══════════════════════════════════════════════════════════════

#[cfg(feature = "orm")]
fn db_snapshot(record: &Record) -> Option<(Pk, NaiveDateTime, Option<String>)> {
    let user_id = user_of(
        record,
        runique_i18n::keys::framework::session::log::DECODE_USER_FOR_BACKUP,
    )?;
    let expires_at = DateTime::from_timestamp(record.expiry_date.unix_timestamp(), 0)
        .map(|dt| dt.naive_utc())
        .unwrap_or_else(|| Utc::now().naive_utc());
    let data = serde_json::to_string(&record.data).trace(
        crate::log::log_level!(session.store),
        runique_i18n::keys::framework::session::log::SERIALIZE_FOR_BACKUP,
    );
    Some((user_id, expires_at, data))
}

tokio::task_local! {
    /// Whether the store refused a session to the request being answered.
    /// Set around the request by the error handler; outside of one there is none.
    static SESSION_REFUSED: Cell<bool>;
}

/// Runs `handler`, and tells whether the store refused it a session
/// meanwhile: the session layer only answers a bare 500 then.
pub(crate) async fn watch_session_refusal<F: Future>(handler: F) -> (F::Output, bool) {
    SESSION_REFUSED
        .scope(Cell::new(false), async {
            let output = handler.await;
            (output, SESSION_REFUSED.with(Cell::get))
        })
        .await
}

/// Estimated in-memory size of a record: what the store keeps around it,
/// what each of its values costs, and its data as JSON.
fn estimate_size(record: &Record) -> usize {
    let data = serde_json::to_string(&record.data)
        .map(|s| s.len())
        .unwrap_or(256);
    STORED_RECORD_SIZE
        .saturating_add(record.data.len().saturating_mul(DATA_ENTRY_SIZE))
        .saturating_add(data)
}

/// A session is protected if it belongs to an authenticated user
/// (`user_id` present) or if the dev set `session_active` with a future timestamp.
fn is_protected(record: &Record) -> bool {
    record.data.contains_key("user_id")
        || record
            .data
            .get("session_active")
            .and_then(Value::as_i64)
            .is_some_and(|ts| ts > OffsetDateTime::now_utc().unix_timestamp())
}

/// The account a record was signed in with. A value that doesn't read as a key
/// is logged under `ctx` (`session.store` channel) and counts as none.
#[track_caller]
fn user_of(record: &Record, ctx: &'static str) -> Option<Pk> {
    let value = record.data.get(SESSION_USER_ID_KEY)?;
    serde_json::from_value::<Pk>(value.clone()).trace(crate::log::log_level!(session.store), ctx)
}

/// A record and its estimated size, worked out once when it is stored.
struct Kept {
    record: Record,
    size: usize,
}

type Shard = HashMap<Id, Kept>;

/// The sessions, split by id over `SHARDS` locks. No lock is ever held across
/// an `.await`: every method takes one, does its work and gives it back.
struct Shards([Mutex<Shard>; SHARDS]);

impl Shards {
    fn new() -> Self {
        Self(std::array::from_fn(|_| Mutex::new(HashMap::new())))
    }

    /// The locked shard `id` falls under. Ids are drawn at random, so their
    /// remainder spreads them evenly. A panic under a lock leaves the map
    /// whole (each change is one insert or one removal): it is used as is.
    fn of(&self, id: &Id) -> MutexGuard<'_, Shard> {
        let index = id.0.rem_euclid(SHARDS as i128) as usize;
        self.0[index].lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The record `id` when it hasn't expired.
    fn unexpired(&self, id: &Id) -> Option<Record> {
        self.of(id)
            .get(id)
            .filter(|kept| kept.record.expiry_date > OffsetDateTime::now_utc())
            .map(|kept| kept.record.clone())
    }

    /// Whether the record `id` is kept and satisfies `test`.
    fn has(&self, id: &Id, test: impl FnOnce(&Record) -> bool) -> bool {
        self.of(id).get(id).is_some_and(|kept| test(&kept.record))
    }

    /// Stores `record` under an id nothing else holds, drawing another one
    /// while it is taken.
    fn insert_new(&self, record: &mut Record, size: usize) {
        loop {
            let mut shard = self.of(&record.id);
            if !shard.contains_key(&record.id) {
                let record = record.clone();
                shard.insert(record.id, Kept { record, size });
                return;
            }
            drop(shard);
            record.id = Id::default();
        }
    }

    /// Stores `record` and returns the size of the one it replaces.
    fn put(&self, record: &Record, size: usize) -> Option<usize> {
        let record = record.clone();
        let replaced = self.of(&record.id).insert(record.id, Kept { record, size });
        replaced.map(|kept| kept.size)
    }

    /// Removes the record `id` when `test` accepts it, and returns its size.
    fn remove_if(&self, id: &Id, test: impl FnOnce(&Record) -> bool) -> Option<usize> {
        let mut shard = self.of(id);
        if !shard.get(id).is_some_and(|kept| test(&kept.record)) {
            return None;
        }
        shard.remove(id).map(|kept| kept.size)
    }

    /// Removes the records `gone` picks, one shard locked at a time, and
    /// returns the bytes they held. A shard left mostly empty gives its
    /// table back: `retain` alone would keep the room of its largest burst.
    fn remove_where(&self, gone: impl Fn(&Id, &Record) -> bool) -> usize {
        let mut freed = 0usize;
        for shard in &self.0 {
            let mut shard = shard.lock().unwrap_or_else(PoisonError::into_inner);
            shard.retain(|id, kept| {
                let leaves = gone(id, &kept.record);
                if leaves {
                    freed = freed.saturating_add(kept.size);
                }
                !leaves
            });
            if shard.capacity() > SHRINK_FLOOR && shard.capacity() / SHRINK_RATIO > shard.len() {
                shard.shrink_to_fit();
            }
        }
        freed
    }
}

// ═══════════════════════════════════════════════════════════════
// CleaningMemoryStore
// ═══════════════════════════════════════════════════════════════

/// `MemoryStore` with automatic purge and watermark protection.
///
/// The sessions are split over several locks, so requests of different
/// visitors don't wait for each other.
///
/// # Behavior
///
/// **Timer (60s)**: purges all expired sessions (anonymous and authenticated).
///
/// **Low watermark**: asynchronous (non-blocking) purge of expired anonymous sessions,
/// one at a time.
///
/// **High watermark**: synchronous emergency purge, one at a time, and not
/// again for a second once one freed nothing.
///   - Phase 1: expired anonymous sessions
///   - Phase 2: all expired sessions (if still exceeded)
///   - If still exceeded → `Error::Backend`: the error handler answers 503
///     with `Retry-After`, a bare 500 leaves without it
///
/// # Session Protection
///
/// Sessions with `user_id` or `session_active` (future timestamp) are never
/// deleted under pressure; only valueless anonymous sessions are sacrificed.
#[derive(Clone)]
pub struct CleaningMemoryStore {
    data: Arc<Shards>,
    size_bytes: Arc<AtomicUsize>,
    /// Set while the low watermark purge runs: one at a time is enough.
    purging: Arc<AtomicBool>,
    /// Set while the emergency purge runs: the requests that come meanwhile
    /// don't read the whole store again.
    emergency_purging: Arc<AtomicBool>,
    /// When the last emergency purge freed nothing, in milliseconds since
    /// the Unix epoch; `i64::MIN` while none did.
    futile_purge_at: Arc<AtomicI64>,
    low_watermark: usize,
    high_watermark: usize,
    /// If `true`, any new connection invalidates existing sessions of the same user.
    exclusive_login: bool,
    /// DB store used to restore authenticated sessions after a restart (warm restart).
    #[cfg(feature = "orm")]
    db_fallback: Option<Arc<RuniqueSessionStore>>,
}

/// Written by hand: the sessions' ids and data never reach a log.
impl std::fmt::Debug for CleaningMemoryStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CleaningMemoryStore")
            .field("size_bytes", &self.size_bytes())
            .field("low_watermark", &self.low_watermark)
            .field("high_watermark", &self.high_watermark)
            .field("exclusive_login", &self.exclusive_login)
            .finish_non_exhaustive()
    }
}

impl Default for CleaningMemoryStore {
    fn default() -> Self {
        Self {
            data: Arc::new(Shards::new()),
            size_bytes: Arc::new(AtomicUsize::new(0)),
            purging: Arc::new(AtomicBool::new(false)),
            emergency_purging: Arc::new(AtomicBool::new(false)),
            futile_purge_at: Arc::new(AtomicI64::new(i64::MIN)),
            low_watermark: LOW_WATERMARK_DEFAULT,
            high_watermark: HIGH_WATERMARK_DEFAULT,
            exclusive_login: false,
            #[cfg(feature = "orm")]
            db_fallback: None,
        }
    }
}

impl CleaningMemoryStore {
    /// Configures memory watermarks.
    ///
    /// - `low`: triggers proactive cleanup (non-blocking)
    /// - `high`: triggers emergency cleanup + refuses if insufficient
    #[must_use]
    pub fn with_watermarks(mut self, low: usize, high: usize) -> Self {
        self.low_watermark = low;
        self.high_watermark = high;
        self
    }

    /// Enables or disables exclusive login.
    ///
    /// If `true`, any new connection automatically invalidates
    /// existing sessions of the same user: only one device connected at a time.
    #[must_use]
    pub fn with_exclusive_login(mut self, exclusive: bool) -> Self {
        self.exclusive_login = exclusive;
        self
    }

    /// Enables DB fallback: authenticated sessions are persisted and restored after a restart.
    #[cfg(feature = "orm")]
    #[must_use]
    pub fn with_db_fallback(mut self, db: Arc<RuniqueSessionStore>) -> Self {
        self.db_fallback = Some(db);
        self
    }

    /// Mirrors a newly created authenticated record to the DB backup.
    ///
    /// No-op for anonymous sessions (no user_id) or when DB fallback is disabled.
    /// A write failure is logged, never silently dropped: a silent backup failure
    /// breaks the "transparent UX after restart" promise without any signal.
    #[cfg(feature = "orm")]
    async fn persist_to_db(&self, record: &Record) {
        let Some(ref db) = self.db_fallback else {
            return;
        };
        let Some(user_id) = user_of(
            record,
            runique_i18n::keys::framework::session::log::DECODE_USER_FOR_BACKUP,
        ) else {
            return;
        };
        let expires_at = DateTime::from_timestamp(record.expiry_date.unix_timestamp(), 0)
            .map(|dt| dt.naive_utc())
            .unwrap_or_else(|| Utc::now().naive_utc());
        let data = serde_json::to_string(&record.data).trace(
            crate::log::log_level!(session.store),
            runique_i18n::keys::framework::session::log::SERIALIZE_FOR_BACKUP,
        );

        if let Err(e) = db
            .upsert_session(&record.id.to_string(), user_id, expires_at, data)
            .await
        {
            // Never silent: a session that isn't saved is lost at the next restart.
            let level = crate::log::log_level!(session.store).unwrap_or(Level::WARN);
            crate::runique_log!(
                level,
                "{}",
                crate::translation::tf(
                    runique_i18n::keys::framework::session::log::SESSION_DB_BACKUP_WRITE_FAILED,
                    &[e]
                )
            );
        }
    }

    #[cfg(feature = "orm")]
    async fn update_db_backup(&self, record: &Record) -> Option<bool> {
        let db = self.db_fallback.as_ref()?;
        let (user_id, expires_at, data) = db_snapshot(record)?;
        match db
            .update_session(&record.id.to_string(), user_id, expires_at, data)
            .await
        {
            Ok(updated) => Some(updated),
            Err(e) => {
                let level = crate::log::log_level!(session.store).unwrap_or(Level::WARN);
                crate::runique_log!(
                    level,
                    "{}",
                    crate::translation::tf(
                        runique_i18n::keys::framework::session::log::SESSION_DB_BACKUP_UPDATE_FAILED,
                        &[e]
                    )
                );
                None
            }
        }
    }

    #[cfg(feature = "orm")]
    async fn evict_if_unchanged(&self, record: &Record) {
        let evicted = self.data.remove_if(&record.id, |cached| {
            cached.expiry_date == record.expiry_date && cached.data == record.data
        });
        if let Some(size) = evicted {
            self.size_bytes.fetch_sub(size, Ordering::Relaxed);
        }
    }

    /// Stores `record`, whose estimated size is `size`, and keeps the store's
    /// size in step with what it replaces.
    fn keep(&self, record: &Record, size: usize) {
        let replaced = self.data.put(record, size).unwrap_or(0);
        if size >= replaced {
            self.size_bytes
                .fetch_add(size.saturating_sub(replaced), Ordering::Relaxed);
        } else {
            self.size_bytes
                .fetch_sub(replaced.saturating_sub(size), Ordering::Relaxed);
        }
    }

    /// Current estimated size of the store in bytes.
    #[must_use]
    pub fn size_bytes(&self) -> usize {
        self.size_bytes.load(Ordering::Relaxed)
    }

    /// `true` if the store has reached its high watermark: a new session `create()`
    /// would be refused after the emergency purge. Exposed so request handlers (login)
    /// can fail **fast and clean** (503 + `Retry-After`) instead of letting tower's
    /// commit-time `create` error bubble up as a generic 500.
    #[must_use]
    pub fn is_saturated(&self) -> bool {
        self.size_bytes.load(Ordering::Relaxed) >= self.high_watermark
    }

    /// Invalidates all active sessions for a user.
    ///
    /// Used to implement exclusive login (only one device at a time).
    /// The current session (new login) should not yet contain `user_id`
    /// at the time of call, so it is preserved.
    pub async fn invalidate_user_sessions(&self, user_id: Pk) {
        let freed = self.data.remove_where(|_, r| {
            user_of(
                r,
                runique_i18n::keys::framework::session::log::DECODE_USER_FOR_INVALIDATE,
            )
            .is_some_and(|id| id == user_id)
        });
        if freed > 0 {
            self.size_bytes.fetch_sub(freed, Ordering::Relaxed);
        }
    }

    /// Spawns the Tokio task for periodic cleanup.
    pub fn spawn_cleanup(&self, period: Duration) {
        let store = self.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(period);
            loop {
                interval.tick().await;
                if let Err(e) = store.delete_expired().await
                    && let Some(level) = crate::log::log_level!(session.cleanup)
                {
                    crate::runique_log!(
                        level,
                        "{}",
                        crate::translation::tf(
                            runique_i18n::keys::framework::session::log::SESSION_CLEANUP_ERROR,
                            &[e]
                        )
                    );
                }
            }
        });
    }

    /// Takes `freed` bytes off the store's size after a purge, and has the
    /// allocator return them to the system when they are worth it.
    fn purged(&self, freed: usize) {
        if freed == 0 {
            return;
        }
        self.size_bytes.fetch_sub(freed, Ordering::Relaxed);
        if freed >= RETURN_MEMORY_FLOOR {
            freed_memory::return_soon();
        }
    }

    /// The emergency purge of the high watermark: the expired anonymous
    /// sessions, then every expired one when that isn't enough. It reads
    /// every session under its locks, so one runs at a time, and none for
    /// `FUTILE_PURGE_PAUSE_MS` after one that freed nothing: a burst of new
    /// visitors has nothing expired to give back, and each of them reading
    /// the whole store would stop it.
    fn purge_in_emergency(&self) {
        let now = OffsetDateTime::now_utc();
        let now_ms = (now.unix_timestamp_nanos() / 1_000_000) as i64;
        let futile_at = self.futile_purge_at.load(Ordering::Relaxed);
        if now_ms.saturating_sub(futile_at) < FUTILE_PURGE_PAUSE_MS {
            return;
        }
        if self
            .emergency_purging
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
            .is_err()
        {
            return;
        }

        // Phase 1: expired anonymous sessions
        let freed = self
            .data
            .remove_where(|_, r| !is_protected(r) && r.expiry_date <= now);
        self.purged(freed);

        // Phase 2: all expired sessions (if still above)
        let mut freed_signed_in = 0;
        if self.size_bytes.load(Ordering::Relaxed) >= self.high_watermark {
            freed_signed_in = self.data.remove_where(|_, r| r.expiry_date <= now);
            self.purged(freed_signed_in);
            if let Some(level) = crate::log::log_level!(session.store) {
                crate::runique_log!(
                    level,
                    "{}",
                    crate::translation::tf(
                        runique_i18n::keys::framework::session::log::HIGH_WATERMARK_BYTES_FREED_EMERGENCY,
                        &[freed.to_string(), freed_signed_in.to_string()]
                    )
                );
            }
        }

        let futile = freed == 0 && freed_signed_in == 0;
        self.futile_purge_at
            .store(if futile { now_ms } else { i64::MIN }, Ordering::Relaxed);
        self.emergency_purging.store(false, Ordering::Release);
    }

    /// Asynchronous purge of expired anonymous sessions (low watermark response).
    async fn purge_anonymous_expired(&self) {
        let now = OffsetDateTime::now_utc();
        let freed = self
            .data
            .remove_where(|_, r| !is_protected(r) && r.expiry_date <= now);

        if freed > 0 {
            self.purged(freed);
            if let Some(level) = crate::log::log_level!(session.store) {
                crate::runique_log!(
                    level,
                    "{}", crate::translation::tf(runique_i18n::keys::framework::session::log::LOW_WATERMARK_BYTES_FREED_EXPIRED_ANONYMOUS, &[freed]));
            }
        }
    }
}

// ═══════════════════════════════════════════════════════════════
// SessionStore
// ═══════════════════════════════════════════════════════════════

#[async_trait]
impl SessionStore for CleaningMemoryStore {
    async fn create(&self, record: &mut Record) -> session_store::Result<()> {
        let current = self.size_bytes.load(Ordering::Relaxed);

        // Low watermark — non-blocking background cleanup, one at a time: a
        // purge reads every session, and one for each new session would keep
        // the whole store busy.
        if current >= self.low_watermark
            && current < self.high_watermark
            && self
                .purging
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
                .is_ok()
        {
            let store = self.clone();
            tokio::spawn(async move {
                store.purge_anonymous_expired().await;
                store.purging.store(false, Ordering::Release);
            });
        }

        // High watermark — synchronous emergency cleanup, then refusal
        if self.size_bytes.load(Ordering::Relaxed) >= self.high_watermark {
            self.purge_in_emergency();
            if self.size_bytes.load(Ordering::Relaxed) >= self.high_watermark {
                let _ = SESSION_REFUSED.try_with(|refused| refused.set(true));
                if let Some(level) = crate::log::log_level!(session.store) {
                    crate::runique_log!(
                        level,
                        "{}", crate::translation::tf(runique_i18n::keys::framework::session::log::SESSION_STORE_SATURATED_BYTES_NEW_SESSION, &[self.size_bytes()]));
                }
                return Err(session_store::Error::Backend(
                    crate::translation::t(
                        runique_i18n::keys::framework::session::error::STORE_CAPACITY_EXCEEDED,
                    )
                    .into_owned(),
                ));
            }
        }

        let size = estimate_size(record);
        if size > MAX_SESSION_RECORD_SIZE
            && let Some(level) = crate::log::log_level!(session.store)
        {
            crate::runique_log!(
                level,
                "{}",
                crate::translation::tf(
                    runique_i18n::keys::framework::session::log::LARGE_SESSION_RECORD_BYTES_AVOID_STORING,
                    &[size]
                )
            );
        }

        self.data.insert_new(record, size);
        self.size_bytes.fetch_add(size, Ordering::Relaxed);

        // cycle_id path: tower-sessions calls create() instead of save() for a
        // recycled session, so we persist here too.
        // Mirror the authoritative in-memory record to the DB backup.
        #[cfg(feature = "orm")]
        self.persist_to_db(record).await;

        Ok(())
    }

    async fn save(&self, record: &Record) -> session_store::Result<()> {
        let new_size = estimate_size(record);

        // Exclusive login: if user_id appears for the first time on this session,
        // invalidate all other sessions for the same user.
        #[cfg(feature = "orm")]
        let mut exclusive_db_invalidate: Option<(Arc<RuniqueSessionStore>, Pk, String)> = None;

        if self.exclusive_login {
            let had_user = self
                .data
                .has(&record.id, |r| r.data.contains_key(SESSION_USER_ID_KEY));
            if let Some(user_id) = user_of(
                record,
                runique_i18n::keys::framework::session::log::DECODE_USER_EXCLUSIVE_CHECK,
            ) && !had_user
            {
                let freed = self.data.remove_where(|id, r| {
                    *id != record.id
                        && user_of(
                            r,
                            runique_i18n::keys::framework::session::log::DECODE_OTHER_USER_EXCLUSIVE_SWEEP,
                        )
                        .is_some_and(|id| id == user_id)
                });
                if freed > 0 {
                    self.size_bytes.fetch_sub(freed, Ordering::Relaxed);
                    if let Some(level) = crate::log::log_level!(session.exclusive_login) {
                        crate::runique_log!(
                            level,
                            user_id = %user_id,
                            "{}", crate::translation::tf(runique_i18n::keys::framework::session::log::EXCLUSIVE_LOGIN_SESSION_S_INVALIDATED_USER, &[freed.to_string(), user_id.to_string()]));
                    }
                }

                // Collect params for DB-level invalidation (executed after lock release).
                #[cfg(feature = "orm")]
                if let Some(ref db) = self.db_fallback {
                    exclusive_db_invalidate = Some((db.clone(), user_id, record.id.to_string()));
                }
            }
        }

        if new_size > MAX_SESSION_RECORD_SIZE
            && let Some(level) = crate::log::log_level!(session.store)
        {
            crate::runique_log!(
                level,
                "{}",
                crate::translation::tf(
                    runique_i18n::keys::framework::session::log::LARGE_SESSION_RECORD_BYTES_AVOID_STORING,
                    &[new_size]
                )
            );
        }

        self.keep(record, new_size);

        #[cfg(feature = "orm")]
        if let Some((db, user_id, cookie_id)) = exclusive_db_invalidate {
            db.invalidate_other_sessions(user_id, &cookie_id)
                .await
                .trace(
                    crate::log::log_level!(session.exclusive_login),
                    runique_i18n::keys::framework::session::log::INVALIDATE_OTHERS_EXCLUSIVE,
                );
        }

        // Update only an existing DB row. A late save after logout must not
        // recreate the revoked cookie_id.
        #[cfg(feature = "orm")]
        if self.update_db_backup(record).await == Some(false) {
            self.evict_if_unchanged(record).await;
        }

        Ok(())
    }

    async fn load(&self, session_id: &Id) -> session_store::Result<Option<Record>> {
        let in_memory = self.data.unexpired(session_id);

        if let Some(record) = in_memory {
            #[cfg(feature = "orm")]
            if let Some(db) = &self.db_fallback
                && let Some(user_id) = record.data.get(SESSION_USER_ID_KEY).and_then(|value| {
                    serde_json::from_value::<Pk>(value.clone()).trace(
                        crate::log::log_level!(session.store),
                        runique_i18n::keys::framework::session::log::DECODE_USER_MEMORY,
                    )
                })
            {
                match db.find_by_cookie_id(&session_id.to_string()).await {
                    Ok(Some(model)) if model.user_id == user_id => return Ok(Some(record)),
                    Ok(_) => {
                        self.evict_if_unchanged(&record).await;
                        return Ok(None);
                    }
                    Err(error) => {
                        if let Some(level) = crate::log::log_level!(session.store) {
                            crate::runique_log!(
                                level,
                                "{}", crate::translation::tf(runique_i18n::keys::framework::session::log::SESSION_DB_VALIDITY_CHECK_FAILED_MEMORY, &[&error]));
                        }
                        return Err(session_store::Error::Backend(error.to_string()));
                    }
                }
            }
            return Ok(Some(record));
        }

        // DB fallback: restores authenticated sessions after a server restart.
        #[cfg(feature = "orm")]
        if let Some(ref db) = self.db_fallback {
            let cookie_id = session_id.to_string();
            // A DB error here (schema drift, missing table) must NOT be swallowed:
            // it silently kills the fallback and surfaces only as "record not found".
            match db.find_by_cookie_id(&cookie_id).await {
                Ok(Some(model)) => {
                    if let Some(data_str) = db.open_session_data(&model)
                        && let Ok(data) = serde_json::from_str::<
                            std::collections::HashMap<String, Value>,
                        >(&data_str)
                        && let Some(data_user_id) =
                            data.get(SESSION_USER_ID_KEY).and_then(|value| {
                                serde_json::from_value::<Pk>(value.clone()).trace(
                                    crate::log::log_level!(session.store),
                                    runique_i18n::keys::framework::session::log::DECODE_USER_DB,
                                )
                            })
                        && data_user_id == model.user_id
                    {
                        let expiry = OffsetDateTime::from_unix_timestamp(
                            model.expires_at.and_utc().timestamp(),
                        )
                        .unwrap_or_else(|_| OffsetDateTime::now_utc());
                        let record = Record {
                            id: *session_id,
                            data,
                            expiry_date: expiry,
                        };
                        // Warm the memory cache
                        self.keep(&record, estimate_size(&record));
                        return Ok(Some(record));
                    }
                }
                Ok(None) => {}
                Err(e) => {
                    if let Some(level) = crate::log::log_level!(session.store) {
                        crate::runique_log!(
                            level,
                            "{}", crate::translation::tf(runique_i18n::keys::framework::session::log::SESSION_DB_FALLBACK_LOAD_FAILED_COOKIE, &[&e]));
                    }
                    return Err(session_store::Error::Backend(e.to_string()));
                }
            }
        }

        Ok(None)
    }

    async fn delete(&self, session_id: &Id) -> session_store::Result<()> {
        if let Some(size) = self.data.remove_if(session_id, |_| true) {
            self.size_bytes.fetch_sub(size, Ordering::Relaxed);
        }

        // Remove from DB too (covers cycle_id() old-ID cleanup and explicit session.delete()).
        // logout() already calls store.delete() before session.flush(), so this is idempotent.
        #[cfg(feature = "orm")]
        if let Some(ref db) = self.db_fallback
            && let Err(error) = db.delete(&session_id.to_string()).await
        {
            if let Some(level) = crate::log::log_level!(session.store) {
                crate::runique_log!(
                    level,
                    "{}",
                    crate::translation::tf(
                        runique_i18n::keys::framework::session::log::DELETE_SESSION_DB_FAILED,
                        &[&error]
                    )
                );
            }
            return Err(session_store::Error::Backend(error.to_string()));
        }

        Ok(())
    }
}

// ═══════════════════════════════════════════════════════════════
// ExpiredDeletion
// ═══════════════════════════════════════════════════════════════

#[async_trait]
impl ExpiredDeletion for CleaningMemoryStore {
    async fn delete_expired(&self) -> session_store::Result<()> {
        let now = OffsetDateTime::now_utc();
        let freed = self.data.remove_where(|_, r| r.expiry_date <= now);
        self.purged(freed);
        Ok(())
    }
}

// ═══════════════════════════════════════════════════════════════
// Tests — read from the logs and from the private state
// ═══════════════════════════════════════════════════════════════

#[cfg(test)]
mod mutation_tests {
    use tower_sessions::{
        SessionStore,
        cookie::time::{Duration as TimeDuration, OffsetDateTime},
        session::{Id, Record},
    };
    use tracing::Level;
    use tracing_test::traced_test;

    use super::{
        CleaningMemoryStore, DATA_ENTRY_SIZE, MAX_SESSION_RECORD_SIZE, STORED_RECORD_SIZE,
        estimate_size,
    };
    use crate::{
        log::{RuniqueLog, log_init, reset_log_for_test},
        schema::pk::Pk,
        translation::tf,
    };
    use runique_i18n::keys::framework::session::log::{
        EXCLUSIVE_LOGIN_SESSION_S_INVALIDATED_USER, LARGE_SESSION_RECORD_BYTES_AVOID_STORING,
        LOW_WATERMARK_BYTES_FREED_EXPIRED_ANONYMOUS,
    };

    #[cfg(feature = "pk-uuid")]
    fn pk(n: u32) -> Pk {
        uuid::Uuid::from_u128(u128::from(n))
    }

    #[cfg(not(feature = "pk-uuid"))]
    fn pk(n: u32) -> Pk {
        n as Pk
    }

    fn record(secs_from_now: i64) -> Record {
        Record {
            id: Id::default(),
            data: Default::default(),
            expiry_date: OffsetDateTime::now_utc() + TimeDuration::seconds(secs_from_now),
        }
    }

    /// The estimated size of a record whose one value is empty: the stored
    /// record, its one value, and the 8 bytes of the JSON `{"k":""}`.
    const SMALLEST_RECORD_SIZE: usize = STORED_RECORD_SIZE + DATA_ENTRY_SIZE + 8;

    /// A record whose estimated size is exactly `total` bytes, from
    /// `SMALLEST_RECORD_SIZE` up.
    fn record_of_size(total: usize) -> Record {
        let mut r = record(3600);
        r.data.insert(
            "k".to_string(),
            serde_json::json!("x".repeat(total - SMALLEST_RECORD_SIZE)),
        );
        assert_eq!(estimate_size(&r), total);
        r
    }

    fn large_message(size: usize) -> String {
        tf(LARGE_SESSION_RECORD_BYTES_AVOID_STORING, &[size])
    }

    fn log_store_at_warn() {
        reset_log_for_test();
        log_init(RuniqueLog::new().session(|s| s.store(Level::WARN).exclusive_login(Level::WARN)));
    }

    #[traced_test]
    #[tokio::test]
    #[serial_test::serial]
    async fn create_warns_only_for_a_record_over_the_maximum_size() {
        log_store_at_warn();
        let store = CleaningMemoryStore::default();
        for size in [SMALLEST_RECORD_SIZE, 2_000, MAX_SESSION_RECORD_SIZE] {
            store.create(&mut record_of_size(size)).await.unwrap();
            assert!(!logs_contain(&large_message(size)), "{size}: no warning");
        }
        for size in [MAX_SESSION_RECORD_SIZE + 1, 60_000] {
            store.create(&mut record_of_size(size)).await.unwrap();
            assert!(logs_contain(&large_message(size)), "{size}: warning");
        }
        reset_log_for_test();
    }

    #[traced_test]
    #[tokio::test]
    #[serial_test::serial]
    async fn save_warns_only_for_a_record_over_the_maximum_size() {
        log_store_at_warn();
        let store = CleaningMemoryStore::default();
        for size in [SMALLEST_RECORD_SIZE, 2_000, MAX_SESSION_RECORD_SIZE] {
            store.save(&record_of_size(size)).await.unwrap();
            assert!(!logs_contain(&large_message(size)), "{size}: no warning");
        }
        for size in [MAX_SESSION_RECORD_SIZE + 1, 60_000] {
            store.save(&record_of_size(size)).await.unwrap();
            assert!(logs_contain(&large_message(size)), "{size}: warning");
        }
        reset_log_for_test();
    }

    #[traced_test]
    #[tokio::test]
    #[serial_test::serial]
    async fn exclusive_login_reports_only_when_it_closed_a_session() {
        log_store_at_warn();
        let store = CleaningMemoryStore::default().with_exclusive_login(true);
        let user = pk(7);
        let signed_in = |user: Pk| {
            let mut r = record(3600);
            r.data
                .insert("user_id".to_string(), serde_json::json!(user));
            r
        };

        // First login of the user: nothing to close, nothing to report.
        let first = signed_in(user);
        store.save(&first).await.unwrap();
        let nothing = tf(
            EXCLUSIVE_LOGIN_SESSION_S_INVALIDATED_USER,
            &["0".to_string(), user.to_string()],
        );
        assert!(!logs_contain(&nothing));

        // Second login: the first session is closed and reported.
        let second = signed_in(user);
        store.save(&second).await.unwrap();
        let one_closed = tf(
            EXCLUSIVE_LOGIN_SESSION_S_INVALIDATED_USER,
            &[estimate_size(&first).to_string(), user.to_string()],
        );
        assert!(logs_contain(&one_closed));
        assert!(store.load(&first.id).await.unwrap().is_none());
        reset_log_for_test();
    }

    #[traced_test]
    #[tokio::test]
    #[serial_test::serial]
    async fn the_low_watermark_purge_reports_only_what_it_freed() {
        log_store_at_warn();
        let store = CleaningMemoryStore::default();

        // Nothing expired and anonymous: nothing freed, nothing reported.
        store.create(&mut record(3600)).await.unwrap();
        store.purge_anonymous_expired().await;
        let freed_none = tf(LOW_WATERMARK_BYTES_FREED_EXPIRED_ANONYMOUS, &[0usize]);
        assert!(!logs_contain(&freed_none));

        let mut expired = record(-5);
        store.create(&mut expired).await.unwrap();
        let size = estimate_size(&expired);
        store.purge_anonymous_expired().await;
        assert!(logs_contain(&tf(
            LOW_WATERMARK_BYTES_FREED_EXPIRED_ANONYMOUS,
            &[size]
        )));
        reset_log_for_test();
    }

    #[cfg(feature = "orm")]
    mod evict {
        use std::sync::atomic::Ordering;

        use super::*;

        async fn cached(store: &CleaningMemoryStore, record: &Record) {
            store.keep(record, estimate_size(record));
        }

        /// `(same expiry, same data)` of the record offered to `evict_if_unchanged`
        /// against the cached one: only a fully identical record evicts.
        async fn evicted(same_expiry: bool, same_data: bool) -> bool {
            let store = CleaningMemoryStore::default();
            let mut stored = record(3600);
            stored.data.insert("a".to_string(), serde_json::json!(1));
            cached(&store, &stored).await;

            let mut offered = stored.clone();
            if !same_expiry {
                offered.expiry_date += TimeDuration::seconds(10);
            }
            if !same_data {
                offered.data.insert("a".to_string(), serde_json::json!(2));
            }
            store.evict_if_unchanged(&offered).await;

            let gone = !store.data.has(&stored.id, |_| true);
            assert_eq!(
                store.size_bytes.load(Ordering::Relaxed) == 0,
                gone,
                "the size follows the eviction"
            );
            gone
        }

        #[tokio::test]
        async fn an_identical_record_is_evicted() {
            assert!(evicted(true, true).await);
        }

        #[tokio::test]
        async fn a_record_that_changed_is_kept() {
            assert!(!evicted(true, false).await, "other data");
            assert!(!evicted(false, true).await, "other expiry");
            assert!(!evicted(false, false).await, "other both");
        }

        #[tokio::test]
        async fn an_unknown_record_evicts_nothing() {
            let store = CleaningMemoryStore::default();
            let kept = record(3600);
            cached(&store, &kept).await;
            store.evict_if_unchanged(&record(3600)).await;
            assert!(store.data.has(&kept.id, |_| true));
            assert_eq!(
                store.size_bytes.load(Ordering::Relaxed),
                estimate_size(&kept)
            );
        }
    }
}
