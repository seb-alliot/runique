use super::*;

#[test]
fn a_failure_after_expiration_starts_a_fresh_counter() {
    let guard = LoginGuard::new().max_attempts(2).lockout_secs(60);
    {
        let mut store = guard.store.lock();
        store.insert(
            "alice".to_string(),
            (2, Instant::now() - Duration::from_secs(61)),
        );
    }

    guard.record_failure("alice");
    assert_eq!(guard.attempts("alice"), 1);
    assert!(!guard.is_locked("alice"));
}

/// Seconds left only for an account at the limit and still inside the
/// lockout: under the limit, expired or unknown, there is nothing to wait.
#[test]
fn the_remaining_lockout_is_given_only_to_a_locked_account() {
    let guard = LoginGuard::new().max_attempts(2).lockout_secs(60);
    assert_eq!(guard.remaining_lockout_secs("nobody"), None);

    guard.record_failure("alice");
    assert_eq!(
        guard.remaining_lockout_secs("alice"),
        None,
        "under the limit"
    );
    guard.record_failure("alice");
    let left = guard.remaining_lockout_secs("alice").unwrap();
    assert!((59..=60).contains(&left), "{left}");

    {
        let mut store = guard.store.lock();
        store.insert(
            "bob".to_string(),
            (2, Instant::now() - Duration::from_secs(30)),
        );
        store.insert(
            "carol".to_string(),
            (2, Instant::now() - Duration::from_secs(61)),
        );
    }
    let left = guard.remaining_lockout_secs("bob").unwrap();
    assert!((29..=30).contains(&left), "{left}");
    assert_eq!(guard.remaining_lockout_secs("carol"), None, "expired");
    assert!(!guard.store.lock().contains_key("carol"), "and purged");
}

#[cfg(feature = "admin")]
#[test]
fn the_cleanup_cadence_follows_the_lockout_within_bounds() {
    let secs = |lockout| {
        LoginGuard::new()
            .lockout_secs(lockout)
            .cleanup_interval()
            .as_secs()
    };
    assert_eq!(secs(0), 1);
    assert_eq!(secs(30), 30);
    assert_eq!(secs(600), 60);
}

// Read straight from the store: `attempts()` would purge the entry itself.
#[tokio::test]
async fn the_background_task_removes_expired_entries() {
    let guard = LoginGuard::new().max_attempts(3).lockout_secs(60);
    {
        let mut store = guard.store.lock();
        store.insert(
            "expired".to_string(),
            (1, Instant::now() - Duration::from_secs(61)),
        );
        store.insert("fresh".to_string(), (1, Instant::now()));
    }

    guard.spawn_cleanup(tokio::time::Duration::from_secs(1));
    tokio::time::sleep(tokio::time::Duration::from_millis(1200)).await;

    let store = guard.store.lock();
    assert!(!store.contains_key("expired"));
    assert!(store.contains_key("fresh"));
}

/// A lockout that lasts no time: the bound is an age of zero.
const NO_LOCKOUT_SECS: u64 = 0;
/// How far after now an entry is dated for its age to read zero.
const DATED_AFTER_NOW: Duration = Duration::from_secs(3600);

// An entry exactly as old as the lockout lasts is over. A real age moves
// while the test runs; the age of an entry dated after now reads zero and
// stays there, the one age a test can hold on the bound.
#[tokio::test]
async fn the_background_task_removes_an_entry_exactly_as_old_as_the_lockout() {
    let guard = LoginGuard::new().lockout_secs(NO_LOCKOUT_SECS);
    guard.store.lock().insert(
        "on the bound".to_string(),
        (1, Instant::now() + DATED_AFTER_NOW),
    );

    guard.spawn_cleanup(tokio::time::Duration::from_secs(1));
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    assert!(!guard.store.lock().contains_key("on the bound"));
}
