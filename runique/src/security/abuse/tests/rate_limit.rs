use super::*;

#[test]
fn an_ipv6_client_is_keyed_by_its_64_and_an_ipv4_one_by_its_address() {
    let key = |ip: &str| limiter_key(ip.parse().unwrap());
    assert_eq!(key("203.0.113.7"), "203.0.113.7");
    assert_ne!(key("203.0.113.7"), key("203.0.113.8"));
    // Same /64, two addresses: one key.
    assert_eq!(
        key("2001:db8:1:2::1"),
        key("2001:db8:1:2:ffff:ffff:ffff:ffff")
    );
    assert_eq!(key("2001:db8:1:2::1"), "2001:db8:1:2::/64");
    // The next /64 is another client.
    assert_ne!(key("2001:db8:1:2::1"), key("2001:db8:1:3::1"));
    // IPv4 through an IPv6 socket stays one key per address.
    assert_eq!(key("::ffff:203.0.113.7"), "203.0.113.7");
    assert_ne!(key("::ffff:203.0.113.7"), key("::ffff:203.0.113.8"));
}

/// Once the window is over, a client seen before counts from zero again.
#[test]
fn an_expired_window_gives_the_client_its_allowance_back() {
    let limiter = RateLimiter::new().max_requests(1).retry_after(60);
    assert!(limiter.is_allowed("client"));
    assert!(!limiter.is_allowed("client"));
    let past = Instant::now().checked_sub(Duration::from_secs(61)).unwrap();
    limiter.store.lock().get_mut("client").unwrap().1 = past;
    assert!(limiter.is_allowed("client"));
    assert!(!limiter.is_allowed("client"), "one request, as before");
}

#[test]
fn test_is_allowed_basic() {
    let limiter = RateLimiter::new().max_requests(3).retry_after(60);
    assert!(limiter.is_allowed("ip1"));
    assert!(limiter.is_allowed("ip1"));
    assert!(limiter.is_allowed("ip1"));
    assert!(!limiter.is_allowed("ip1"));
    // different key unaffected
    assert!(limiter.is_allowed("ip2"));
}

#[test]
fn test_only_methods_skips_unlisted() {
    let limiter = RateLimiter::new()
        .max_requests(2)
        .retry_after(60)
        .only_methods(vec![Method::POST]);

    // GET is not counted — can call indefinitely
    for _ in 0..10 {
        // simulate method check as the middleware does
        let method = Method::GET;
        let methods = limiter.methods.as_ref().unwrap();
        assert!(!methods.contains(&method), "GET should not be in the list");
    }

    // POST IS counted
    assert!(limiter.is_allowed("ip1"));
    assert!(limiter.is_allowed("ip1"));
    assert!(!limiter.is_allowed("ip1"));
}

#[test]
fn test_only_methods_counts_listed() {
    let limiter = RateLimiter::new()
        .max_requests(1)
        .retry_after(60)
        .only_methods(vec![Method::POST, Method::PUT]);

    let methods = limiter.methods.as_ref().unwrap();
    assert!(methods.contains(&Method::POST));
    assert!(methods.contains(&Method::PUT));
    assert!(!methods.contains(&Method::GET));
    assert!(!methods.contains(&Method::DELETE));
}

#[test]
fn test_no_methods_filter_counts_all() {
    let limiter = RateLimiter::new().max_requests(1).retry_after(60);
    assert!(limiter.methods.is_none());
    assert!(limiter.is_allowed("ip1"));
    assert!(!limiter.is_allowed("ip1"));
}

#[test]
fn test_retry_after_secs_unknown_key() {
    let limiter = RateLimiter::new().max_requests(5).retry_after(60);
    assert_eq!(limiter.retry_after_secs("unknown"), 0);
}

#[test]
fn test_retry_after_secs_known_key() {
    let limiter = RateLimiter::new().max_requests(1).retry_after(60);
    let _ = limiter.is_allowed("ip1");
    let _ = limiter.is_allowed("ip1"); // exceeds limit
    let remaining = limiter.retry_after_secs("ip1");
    assert!(remaining > 0 && remaining <= 60);
}
