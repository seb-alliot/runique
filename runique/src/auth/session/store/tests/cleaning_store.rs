use tower_sessions::{
    SessionStore,
    cookie::time::{Duration as TimeDuration, OffsetDateTime},
    session::{Id, Record},
};
use tracing::Level;
use tracing_test::traced_test;

use super::{
    CleaningMemoryStore, DATA_ENTRY_SIZE, MAX_SESSION_RECORD_SIZE, STORED_RECORD_SIZE, data_as_json,
};
use crate::{
    log::{RuniqueLog, log_init, reset_log_for_test},
    schema::pk_type::Pk,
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

fn estimate_size(record: &Record) -> usize {
    super::estimate_size(record, data_as_json(record).as_deref())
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
    store.purge_anonymous_expired();
    let freed_none = tf(LOW_WATERMARK_BYTES_FREED_EXPIRED_ANONYMOUS, &[0usize]);
    assert!(!logs_contain(&freed_none));

    let mut expired = record(-5);
    store.create(&mut expired).await.unwrap();
    let size = estimate_size(&expired);
    store.purge_anonymous_expired();
    assert!(logs_contain(&tf(
        LOW_WATERMARK_BYTES_FREED_EXPIRED_ANONYMOUS,
        &[size]
    )));
    reset_log_for_test();
}

/// The size of what the store holds, read record by record.
fn held(store: &CleaningMemoryStore) -> usize {
    let shards = store.data.shards.iter();
    shards
        .map(|shard| {
            let shard = shard
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            shard.values().map(|kept| kept.size).sum::<usize>()
        })
        .sum()
}

/// A test that panics halfway (it may log, and a log sink is the project's
/// code) has already removed some records: they are counted off all the same.
#[tokio::test]
async fn the_size_stays_exact_when_a_removal_panics() {
    use std::{
        panic::{AssertUnwindSafe, catch_unwind},
        sync::atomic::{AtomicUsize, Ordering},
    };
    let store = CleaningMemoryStore::default();
    for _ in 0..500 {
        store.create(&mut record(3600)).await.unwrap();
    }
    let before = store.size_bytes();
    let seen = AtomicUsize::new(0);
    let removal = catch_unwind(AssertUnwindSafe(|| {
        store.data.remove_where(|_, _| {
            assert!(seen.fetch_add(1, Ordering::Relaxed) < 200, "halfway");
            true
        })
    }));
    assert!(removal.is_err());
    assert!(store.size_bytes() < before, "some records are gone");
    assert_eq!(store.size_bytes(), held(&store));
}

/// Records written, replaced and removed from several threads at once: the
/// size is the sum of what is left, and never wraps below zero meanwhile.
#[test]
fn the_size_follows_concurrent_writes() {
    let store = CleaningMemoryStore::default();
    let ids: Vec<Id> = (0..32).map(Id).collect();
    std::thread::scope(|scope| {
        for thread in 0..8usize {
            let (store, ids) = (&store, &ids);
            scope.spawn(move || {
                for turn in 0..2_000usize {
                    let mut written = record(3600);
                    written.id = ids[(turn * 7 + thread) % ids.len()];
                    match (turn + thread) % 3 {
                        0 => store.data.remove_if(&written.id, |_| true),
                        step => {
                            store.data.put(&written, step * 100 + turn % 50);
                        }
                    }
                    assert!(store.size_bytes() < 1_000_000, "wrapped below zero");
                }
            });
        }
    });
    assert_eq!(store.size_bytes(), held(&store));
}

/// A purge that ends in a panic gives its turn back, like any other.
#[tokio::test]
async fn a_purge_that_panics_does_not_stop_the_next_ones() {
    let store = CleaningMemoryStore::default();
    let turn = std::sync::Arc::clone(&store.purging)
        .try_lock_owned()
        .unwrap();
    let ended = tokio::spawn(async move {
        let _turn = turn;
        panic!("the thread was refused");
    })
    .await;
    assert!(ended.is_err());
    assert!(store.purging.try_lock().is_ok());
}

/// One emergency purge at a time, and none for a second after a futile one.
#[tokio::test]
async fn an_emergency_purge_waits_after_one_that_freed_nothing() {
    let store = CleaningMemoryStore::default().with_watermarks(1, 1);
    store.data.put(&record(3600), 500);
    store.purge_in_emergency();
    assert!(store.emergency.try_lock().unwrap().is_some(), "futile");

    store.data.put(&record(-5), 500);
    store.purge_in_emergency();
    assert_eq!(store.size_bytes(), 1_000, "still in the pause");

    *store.emergency.try_lock().unwrap() = None;
    let running = store.emergency.try_lock().unwrap();
    store.purge_in_emergency();
    assert_eq!(store.size_bytes(), 1_000, "one is already running");
    drop(running);

    store.purge_in_emergency();
    assert_eq!(store.size_bytes(), 500);
    assert!(store.emergency.try_lock().unwrap().is_none(), "it freed");
}

#[cfg(feature = "orm")]
mod evict {
    use super::*;

    fn cached(store: &CleaningMemoryStore, record: &Record) {
        store.data.put(record, estimate_size(record));
    }

    /// `(same expiry, same data)` of the record offered to `evict_if_unchanged`
    /// against the cached one: only a fully identical record evicts.
    async fn evicted(same_expiry: bool, same_data: bool) -> bool {
        let store = CleaningMemoryStore::default();
        let mut stored = record(3600);
        stored.data.insert("a".to_string(), serde_json::json!(1));
        cached(&store, &stored);

        let mut offered = stored.clone();
        if !same_expiry {
            offered.expiry_date += TimeDuration::seconds(10);
        }
        if !same_data {
            offered.data.insert("a".to_string(), serde_json::json!(2));
        }
        store.evict_if_unchanged(&offered);

        let gone = !store.data.has(&stored.id, |_| true);
        assert_eq!(
            store.size_bytes() == 0,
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
        cached(&store, &kept);
        store.evict_if_unchanged(&record(3600));
        assert!(store.data.has(&kept.id, |_| true));
        assert_eq!(store.size_bytes(), estimate_size(&kept));
    }
}

/// When a signed-in session goes back to the database: `saved_for` answers
/// `Some` for a record that can be stored without a write.
#[cfg(feature = "orm")]
mod saved_for {
    use super::{super::Kept, *};

    fn kept(record: &Record) -> Kept {
        let mut kept = Kept::new(record.clone(), 0);
        kept.saved_until = Some(record.expiry_date);
        kept
    }

    fn later(record: &Record, by: TimeDuration) -> Record {
        let mut later = record.clone();
        later.expiry_date += by;
        later
    }

    #[test]
    fn an_expiry_less_than_a_minute_ahead_needs_no_write() {
        let stored = record(3600);
        let kept = kept(&stored);
        for seconds in [0, 1, 59] {
            let next = later(&stored, TimeDuration::seconds(seconds));
            assert_eq!(kept.saved_for(&next), Some(stored.expiry_date), "{seconds}");
        }
        for seconds in [60, 61, 600] {
            let next = later(&stored, TimeDuration::seconds(seconds));
            assert_eq!(kept.saved_for(&next), None, "{seconds}");
        }
    }

    #[test]
    fn a_shorter_expiry_is_written() {
        let stored = record(3600);
        let sooner = later(&stored, TimeDuration::seconds(-1));
        assert_eq!(kept(&stored).saved_for(&sooner), None);
    }

    #[test]
    fn changed_data_is_written() {
        let stored = record(3600);
        let mut changed = stored.clone();
        changed.data.insert("a".to_string(), serde_json::json!(1));
        assert_eq!(kept(&stored).saved_for(&changed), None);
    }

    #[test]
    fn a_short_session_is_written_before_it_ends_in_the_database() {
        let stored = record(40);
        let kept = kept(&stored);
        assert!(
            kept.saved_for(&later(&stored, TimeDuration::seconds(1)))
                .is_some()
        );
        assert!(
            kept.saved_for(&later(&stored, TimeDuration::seconds(5)))
                .is_none()
        );
    }

    #[test]
    fn a_record_the_database_does_not_hold_is_written() {
        let stored = record(3600);
        assert_eq!(Kept::new(stored.clone(), 0).saved_for(&stored), None);
    }
}
