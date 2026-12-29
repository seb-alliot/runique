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
        store.store_record(record, estimate_size(record));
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
