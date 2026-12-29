use tracing_test::traced_test;

use super::{
    AUTH_SESSION_TTL_SECS, DEFAULT_AUTH_SESSION_TTL_SECS, auth_session_ttl_secs, resolve_ttl_secs,
    set_auth_session_ttl_secs,
};

// Set once, the duration never changes: one that differs is told in the
// journal, the same one again is not.
#[traced_test]
#[test]
fn a_second_duration_changes_nothing_and_only_one_that_differs_is_logged() {
    // Whoever set it first in this process, it is set from here on.
    set_auth_session_ttl_secs(DEFAULT_AUTH_SESSION_TTL_SECS);
    let recorded = auth_session_ttl_secs();
    let logged = |attempted: i64| {
        let word = format!("attempted={attempted}");
        let found = std::cell::Cell::new(false);
        logs_assert(|lines: &[&str]| {
            found.set(
                lines
                    .iter()
                    .any(|line| line.split_whitespace().any(|part| part == word)),
            );
            Ok(())
        });
        found.get()
    };

    set_auth_session_ttl_secs(recorded);
    assert!(!logged(recorded), "the same duration again");

    set_auth_session_ttl_secs(recorded + 1);
    assert!(logged(recorded + 1), "another duration");
    assert_eq!(auth_session_ttl_secs(), recorded);
}

// Process-wide and set once: the default is the value given, so no other
// test of this process signs in with another lifetime.
#[test]
fn the_duration_given_at_build_time_is_the_one_a_sign_in_reads() {
    set_auth_session_ttl_secs(DEFAULT_AUTH_SESSION_TTL_SECS);
    let recorded = AUTH_SESSION_TTL_SECS.get().copied();
    assert!(recorded.is_some(), "nothing recorded");
    assert_eq!(Some(auth_session_ttl_secs()), recorded);
}

#[test]
fn ttl_uses_builder_value_else_default() {
    // Builder set a duration → use it as-is (cookie + DB stay aligned).
    assert_eq!(resolve_ttl_secs(Some(172_800)), 172_800);
    // No builder → explicit 24h default, never 0/a panic.
    assert_eq!(resolve_ttl_secs(None), DEFAULT_AUTH_SESSION_TTL_SECS);
    assert_eq!(DEFAULT_AUTH_SESSION_TTL_SECS, 86_400);
}
