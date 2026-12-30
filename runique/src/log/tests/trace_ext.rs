use tracing::Level;
use tracing_test::traced_test;

use super::TraceResult;

#[traced_test]
#[test]
fn trace_logs_error_and_caller_location_then_returns_none() {
    let r: Result<i32, &str> = Err("kaboom");
    assert!(r.trace(Some(Level::WARN), "while doing X").is_none());
    assert!(logs_contain("while doing X"));
    assert!(logs_contain("kaboom"));
    // #[track_caller] → the logged `at` points back to this test file.
    assert!(logs_contain("trace_ext.rs"));
}

#[traced_test]
#[test]
fn trace_is_silent_when_level_is_none() {
    let r: Result<i32, &str> = Err("hidden error");
    assert!(r.trace(None, "should not appear").is_none());
    assert!(!logs_contain("should not appear"));
    assert!(!logs_contain("hidden error"));
}

#[traced_test]
#[test]
fn trace_passes_ok_through_without_logging() {
    let r: Result<i32, &str> = Ok(7);
    assert_eq!(r.trace(Some(Level::WARN), "ok ctx"), Some(7));
    assert!(!logs_contain("ok ctx"));
}

#[traced_test]
#[test]
fn trace_or_is_never_silent_even_when_category_disabled() {
    let r: Result<(), &str> = Err("floor me");
    // category off (None) but the floor still emits at WARN
    assert!(r.trace_or(None, Level::WARN, "floored ctx").is_none());
    assert!(logs_contain("floored ctx"));
    assert!(logs_contain("floor me"));
    assert!(logs_contain("trace_ext.rs"), "the place of the caller");
    assert!(!logs_contain("src/log/trace_ext.rs"));
}

#[traced_test]
#[test]
fn trace_or_default_returns_default_and_logs() {
    let r: Result<u32, &str> = Err("bad value");
    assert_eq!(r.trace_or_default(Some(Level::INFO), "to default"), 0);
    assert!(logs_contain("to default"));
    assert!(logs_contain("bad value"));
    assert!(logs_contain("trace_ext.rs"), "the place of the caller");
    assert!(!logs_contain("src/log/trace_ext.rs"));
}

#[traced_test]
#[test]
fn runique_log_macro_emits_at_the_given_level() {
    crate::runique_log!(Level::INFO, item = 3, "macro speaks");
    assert!(logs_contain("macro speaks"));
}

#[traced_test]
#[serial_test::serial]
#[test]
fn gated_site_emits_only_when_its_category_is_configured() {
    use crate::log::{RuniqueLog, log_init, reset_log_for_test};

    // Disabled category → the canonical `if let Some(level) = …` gate stays silent.
    reset_log_for_test();
    log_init(RuniqueLog::new());
    if let Some(level) = crate::log::log_level!(db.query) {
        crate::runique_log!(level, "db query while disabled");
    }
    assert!(!logs_contain("db query while disabled"));

    // Enabled category → the same gate emits.
    reset_log_for_test();
    log_init(RuniqueLog::new().db(|d| d.query(Level::WARN)));
    if let Some(level) = crate::log::log_level!(db.query) {
        crate::runique_log!(level, "db query while enabled");
    }
    assert!(logs_contain("db query while enabled"));
    reset_log_for_test();
}
