use super::*;

#[test]
fn test_extract_host() {
    assert_eq!(extract_host("https://evil.com/path"), Some("evil.com"));
    assert_eq!(
        extract_host("http://evil.com:8080/path"),
        Some("evil.com:8080")
    );
    assert_eq!(extract_host("//evil.com/path"), Some("evil.com"));
    assert_eq!(extract_host("/relative"), None);
    assert_eq!(extract_host("https://evil.com"), Some("evil.com"));
    assert_eq!(extract_host("https://evil.com?q=1"), Some("evil.com"));
}

#[test]
fn test_is_local_host() {
    // hostname
    assert!(is_local_host("localhost"));
    assert!(is_local_host("localhost:8080"));
    assert!(!is_local_host("notlocalhost.com"));
    assert!(!is_local_host("localhost.evil.com"));

    // IPv4 loopback range 127.0.0.0/8
    assert!(is_local_host("127.0.0.1"));
    assert!(is_local_host("127.0.0.1:3000"));
    assert!(is_local_host("127.0.0.2"));
    assert!(is_local_host("127.1.2.3"));
    assert!(is_local_host("127.255.255.255"));
    assert!(!is_local_host("128.0.0.1"));
    assert!(!is_local_host("127.evil.com"));
    assert!(!is_local_host("127.0.0.1.evil.com:443"));

    // IPv6 loopback
    assert!(is_local_host("[::1]"));
    assert!(is_local_host("[::1]:8080"));
    assert!(is_local_host("[0:0:0:0:0:0:0:1]"));
    assert!(is_local_host("[0:0:0:0:0:0:0:1]:443"));

    // IPv4-mapped IPv6 loopback
    assert!(is_local_host("[::ffff:127.0.0.1]"));
    assert!(is_local_host("[::ffff:7f00:1]"));
    assert!(is_local_host("[::FFFF:127.0.0.1]")); // uppercase

    assert!(!is_local_host("evil.com"));
    assert!(!is_local_host("[::2]"));

    // Addresses that only start like a mapped loopback.
    for other in [
        "[::ffff:7f0:1]",
        "[::ffff:7ff:ffff]",
        "[::ffff:7f:1]",
        "[::ffff:127.evil.com]",
        "[::ffff:128.0.0.1]",
        "[]",
        "[",
    ] {
        assert!(!is_local_host(other), "{other}");
    }
}
