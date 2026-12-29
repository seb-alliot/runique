use super::*;

#[test]
fn the_cleanup_cadence_follows_the_window_within_bounds() {
    let secs = |window| {
        RateLimiter::new()
            .retry_after(window)
            .cleanup_interval()
            .as_secs()
    };
    assert_eq!(secs(0), 1);
    assert_eq!(secs(30), 30);
    assert_eq!(secs(600), 60);
}

// Read straight from the store: `retry_after_secs()` would purge the key itself.
#[tokio::test]
async fn the_background_task_removes_expired_keys() {
    let limiter = RateLimiter::new().max_requests(5).retry_after(60);
    {
        let mut store = limiter.store.lock();
        store.insert(
            "expired".to_string(),
            (1, Instant::now() - Duration::from_secs(61)),
        );
        store.insert("fresh".to_string(), (1, Instant::now()));
    }

    limiter.spawn_cleanup(tokio::time::Duration::from_secs(1));
    tokio::time::sleep(tokio::time::Duration::from_millis(1200)).await;

    let store = limiter.store.lock();
    assert!(!store.contains_key("expired"));
    assert!(store.contains_key("fresh"));
}

#[test]
fn retry_after_removes_an_expired_key() {
    let limiter = RateLimiter::new().max_requests(1).retry_after(0);
    assert!(limiter.is_allowed("expired"));
    assert_eq!(limiter.retry_after_secs("expired"), 0);
    assert!(
        !limiter.store.lock().contains_key("expired"),
        "expired entry should be removed when observed"
    );
}
