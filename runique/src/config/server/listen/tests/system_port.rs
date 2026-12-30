use super::refuse_system_port;

fn refused(port: u16) -> bool {
    refuse_system_port(port).is_err()
}

#[test]
fn a_site_may_take_the_web_ports_and_the_usual_ones() {
    for port in [80, 443, 3000, 5000, 8080, 8443, u16::MAX] {
        assert!(!refused(port), "{port}");
    }
}

#[test]
fn zero_names_no_port() {
    assert!(refused(0));
}

#[test]
fn the_refusal_names_the_port() {
    let error = refuse_system_port(25).unwrap_err().to_string();
    assert!(error.contains("PORT=25"), "{error}");
}

#[cfg(not(windows))]
#[test]
fn everything_else_below_1024_is_refused() {
    for port in (1..1024).filter(|port| ![80, 443].contains(port)) {
        assert!(refused(port), "{port}");
    }
    assert!(!refused(1024));
}

/// Windows keeps no range: a low port without a service stays open, a service
/// above 1023 is refused.
#[cfg(windows)]
#[test]
fn only_the_ports_of_a_service_are_refused() {
    for port in [135, 139, 445, 3389, 5985, 5986] {
        assert!(refused(port), "{port}");
    }
    for port in [81, 1000, 1024] {
        assert!(!refused(port), "{port}");
    }
}
