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
    cookie::time::{Duration as TimeDuration, OffsetDateTime},
    session::{Id, Record},
    session_store::{self, ExpiredDeletion},
};

use super::freed_memory;
#[cfg(feature = "orm")]
use super::session_db::RuniqueSessionStore;
use crate::{auth::constants::SESSION_USER_ID_KEY, schema::pk_type::Pk};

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

/// How far the expiry of a signed-in session may move before the database is
/// told: a session whose data didn't change is written once per step, not on
/// each request.
#[cfg(feature = "orm")]
const EXPIRY_STEP: TimeDuration = TimeDuration::minutes(1);

/// The step never exceeds this fraction of what the session has left, so that
/// one shorter than `EXPIRY_STEP` doesn't end in the database while in use.
#[cfg(feature = "orm")]
const EXPIRY_STEP_FRACTION: i32 = 10;

/// Locks the sessions are split over. Two requests only wait for each other
/// when their sessions fall under the same one.
const SHARDS: usize = 64;

// ═══════════════════════════════════════════════════════════════
// Internal helpers
// ═══════════════════════════════════════════════════════════════

#[cfg(feature = "orm")]
fn db_snapshot(
    record: &Record,
    data: Option<String>,
) -> Option<(Pk, NaiveDateTime, Option<String>)> {
    let user_id = user_of(record, |error| {
        crate::log::session::user_not_decoded_for_backup(error)
    })?;
    let expires_at = DateTime::from_timestamp(record.expiry_date.unix_timestamp(), 0)
        .map(|dt| dt.naive_utc())
        .unwrap_or_else(|| Utc::now().naive_utc());
    Some((user_id, expires_at, data.or_else(|| data_as_json(record))))
}

/// The data of `record` as JSON: what its size is estimated from, and what
/// the database stores.
fn data_as_json(record: &Record) -> Option<String> {
    serde_json::to_string(&record.data)
        .inspect_err(|error| crate::log::session::data_not_serialized(error))
        .ok()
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
/// what each of its values costs, and `json`, its data.
fn estimate_size(record: &Record, json: Option<&str>) -> usize {
    let data = json.map_or(256, str::len);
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
/// is given to `tell`, which logs it, and counts as none.
fn user_of(record: &Record, tell: impl FnOnce(&serde_json::Error)) -> Option<Pk> {
    let value = record.data.get(SESSION_USER_ID_KEY)?;
    serde_json::from_value::<Pk>(value.clone())
        .inspect_err(tell)
        .ok()
}

/// A record and its estimated size, worked out once when it is stored.
struct Kept {
    record: Record,
    size: usize,
    /// The expiry the database holds for this record, along with its data as
    /// they are here. `None` while the database isn't known to hold them.
    #[cfg(feature = "orm")]
    saved_until: Option<OffsetDateTime>,
}

impl Kept {
    fn new(record: Record, size: usize) -> Self {
        Self {
            record,
            size,
            #[cfg(feature = "orm")]
            saved_until: None,
        }
    }

    /// The expiry the database holds, when `record` can be stored without
    /// telling it: same data, and an expiry less than a step ahead.
    #[cfg(feature = "orm")]
    fn saved_for(&self, record: &Record) -> Option<OffsetDateTime> {
        let saved_until = self.saved_until?;
        let ahead = record.expiry_date - saved_until;
        let left = record.expiry_date - OffsetDateTime::now_utc();
        let step = EXPIRY_STEP.min(left / EXPIRY_STEP_FRACTION);
        (ahead >= TimeDuration::ZERO && ahead < step && self.record.data == record.data)
            .then_some(saved_until)
    }
}

/// What storing a record found in its place.
struct Replaced {
    /// The size of the record it replaces, zero without one.
    size: usize,
    /// Whether the database already holds what was stored.
    #[cfg(feature = "orm")]
    in_database: bool,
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
                shard.insert(record.id, Kept::new(record, size));
                return;
            }
            drop(shard);
            record.id = Id::default();
        }
    }

    /// The size of the record kept under this id, when it holds the same data.
    fn size_if_unchanged(&self, record: &Record) -> Option<usize> {
        self.of(&record.id)
            .get(&record.id)
            .filter(|kept| kept.record.data == record.data)
            .map(|kept| kept.size)
    }

    /// Stores `record`, and tells what it replaces.
    fn put(&self, record: &Record, size: usize) -> Replaced {
        let mut shard = self.of(&record.id);
        #[cfg_attr(not(feature = "orm"), allow(unused_mut))]
        let mut stored = Kept::new(record.clone(), size);
        #[cfg(feature = "orm")]
        {
            stored.saved_until = shard
                .get(&record.id)
                .and_then(|kept| kept.saved_for(record));
        }
        #[cfg(feature = "orm")]
        let in_database = stored.saved_until.is_some();
        Replaced {
            size: shard.insert(record.id, stored).map_or(0, |kept| kept.size),
            #[cfg(feature = "orm")]
            in_database,
        }
    }

    /// Notes that the database holds `record`, unless another request stored
    /// something else under its id meanwhile.
    #[cfg(feature = "orm")]
    fn mark_saved(&self, record: &Record) {
        if let Some(kept) = self.of(&record.id).get_mut(&record.id)
            && kept.record.expiry_date == record.expiry_date
            && kept.record.data == record.data
        {
            kept.saved_until = Some(record.expiry_date);
        }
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
    async fn persist_to_db(&self, record: &Record, json: Option<String>) {
        let Some(ref db) = self.db_fallback else {
            return;
        };
        let Some((user_id, expires_at, data)) = db_snapshot(record, json) else {
            return;
        };

        match db
            .upsert_session(&record.id.to_string(), user_id, expires_at, data)
            .await
        {
            Ok(()) => self.data.mark_saved(record),
            // Never silent: a session that isn't saved is lost at the next restart.
            Err(e) => {
                crate::log::session::backup_not_written(&e);
            }
        }
    }

    #[cfg(feature = "orm")]
    async fn update_db_backup(&self, record: &Record, json: Option<String>) -> Option<bool> {
        let db = self.db_fallback.as_ref()?;
        let (user_id, expires_at, data) = db_snapshot(record, json)?;
        match db
            .update_session(&record.id.to_string(), user_id, expires_at, data)
            .await
        {
            Ok(updated) => {
                if updated {
                    self.data.mark_saved(record);
                }
                Some(updated)
            }
            Err(e) => {
                crate::log::session::backup_not_updated(&e);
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
    fn store_record(&self, record: &Record, size: usize) -> Replaced {
        let replaced = self.data.put(record, size);
        if size >= replaced.size {
            self.size_bytes
                .fetch_add(size.saturating_sub(replaced.size), Ordering::Relaxed);
        } else {
            self.size_bytes
                .fetch_sub(replaced.size.saturating_sub(size), Ordering::Relaxed);
        }
        replaced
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
            user_of(r, |error| {
                crate::log::session::user_not_decoded_for_invalidation(error)
            })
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
                if let Err(e) = store.delete_expired().await {
                    crate::log::session::cleanup_failed(&e);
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
            crate::log::session::high_watermark_reached(freed, freed_signed_in);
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
            crate::log::session::low_watermark_reached(freed);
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
                crate::log::session::store_full(self.size_bytes());
                return Err(session_store::Error::Backend(
                    crate::translation::t(
                        runique_i18n::keys::framework::session::error::STORE_CAPACITY_EXCEEDED,
                    )
                    .into_owned(),
                ));
            }
        }

        let json = data_as_json(record);
        let size = estimate_size(record, json.as_deref());
        if size > MAX_SESSION_RECORD_SIZE {
            crate::log::session::large_record(size);
        }

        self.data.insert_new(record, size);
        self.size_bytes.fetch_add(size, Ordering::Relaxed);

        // cycle_id path: tower-sessions calls create() instead of save() for a
        // recycled session, so we persist here too.
        // Mirror the authoritative in-memory record to the DB backup.
        #[cfg(feature = "orm")]
        self.persist_to_db(record, json).await;

        Ok(())
    }

    async fn save(&self, record: &Record) -> session_store::Result<()> {
        // Converted only when the data changed: their size is known otherwise.
        let (new_size, json) = match self.data.size_if_unchanged(record) {
            Some(size) => (size, None),
            None => {
                let json = data_as_json(record);
                (estimate_size(record, json.as_deref()), json)
            }
        };

        // Exclusive login: if user_id appears for the first time on this session,
        // invalidate all other sessions for the same user.
        #[cfg(feature = "orm")]
        let mut exclusive_db_invalidate: Option<(Arc<RuniqueSessionStore>, Pk, String)> = None;

        if self.exclusive_login {
            let had_user = self
                .data
                .has(&record.id, |r| r.data.contains_key(SESSION_USER_ID_KEY));
            if let Some(user_id) = user_of(record, |error| {
                crate::log::session::user_not_decoded_at_exclusive_login(error)
            }) && !had_user
            {
                let freed = self.data.remove_where(|id, r| {
                    *id != record.id
                        && user_of(r, |error| {
                            crate::log::session::other_user_not_decoded(error)
                        })
                        .is_some_and(|id| id == user_id)
                });
                if freed > 0 {
                    self.size_bytes.fetch_sub(freed, Ordering::Relaxed);
                    crate::log::session::other_sessions_closed(&user_id, freed, &user_id);
                }

                // Collect params for DB-level invalidation (executed after lock release).
                #[cfg(feature = "orm")]
                if let Some(ref db) = self.db_fallback {
                    exclusive_db_invalidate = Some((db.clone(), user_id, record.id.to_string()));
                }
            }
        }

        if new_size > MAX_SESSION_RECORD_SIZE {
            crate::log::session::large_record(new_size);
        }

        let replaced = self.store_record(record, new_size);

        #[cfg(feature = "orm")]
        if let Some((db, user_id, cookie_id)) = exclusive_db_invalidate {
            db.invalidate_other_sessions(user_id, &cookie_id)
                .await
                .inspect_err(|error| crate::log::session::other_rows_not_deleted(error))
                .ok();
        }

        // Update only an existing DB row. A late save after logout must not
        // recreate the revoked cookie_id. A row revoked while nothing is
        // written is seen by the next `load`.
        #[cfg(feature = "orm")]
        if !replaced.in_database && self.update_db_backup(record, json).await == Some(false) {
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
                    serde_json::from_value::<Pk>(value.clone())
                        .inspect_err(|error| {
                            crate::log::session::user_not_decoded_from_memory(error)
                        })
                        .ok()
                })
            {
                match db.find_owner(&session_id.to_string()).await {
                    Ok(Some(owner)) if owner == user_id => return Ok(Some(record)),
                    Ok(_) => {
                        self.evict_if_unchanged(&record).await;
                        return Ok(None);
                    }
                    Err(error) => {
                        crate::log::session::validity_check_failed(&error);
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
                                serde_json::from_value::<Pk>(value.clone())
                                    .inspect_err(|error| {
                                        crate::log::session::user_not_decoded_from_database(error)
                                    })
                                    .ok()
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
                        self.store_record(&record, estimate_size(&record, Some(&data_str)));
                        self.data.mark_saved(&record);
                        return Ok(Some(record));
                    }
                }
                Ok(None) => {}
                Err(e) => {
                    crate::log::session::load_from_database_failed(&e);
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
            crate::log::session::delete_from_database_failed(&error);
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
#[path = "tests/cleaning_store.rs"]
mod mutation_tests;
