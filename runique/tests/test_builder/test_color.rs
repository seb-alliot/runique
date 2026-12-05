//! The colors of what a test prints: only when someone is reading. The
//! console of `runique test` is piped, so it says through `RUNIQUE_TEST_COLOR`
//! that a terminal is on the other end; `NO_COLOR` always wins.
use std::{io::IsTerminal, time::Duration};

use runique::{
    runique_test::{FormatResult, QueryTrace, Reason},
    versions::TEST_COLOR_ENV,
};
use serial_test::serial;

use crate::utils::env::{del_env, set_env};

/// What a result with one query prints, under the given `NO_COLOR` and
/// `RUNIQUE_TEST_COLOR` (`None` = not set); the environment is put back.
fn printed_with(no_color: Option<&str>, forced: Option<&str>) -> String {
    let before = (
        std::env::var("NO_COLOR").ok(),
        std::env::var(TEST_COLOR_ENV).ok(),
    );
    for (key, value) in [("NO_COLOR", no_color), (TEST_COLOR_ENV, forced)] {
        match value {
            Some(value) => set_env(key, value),
            None => del_env(key),
        }
    }
    let result = FormatResult::<String> {
        name_test: "blog::add".into(),
        reason: Reason::Win,
        trace: vec![QueryTrace {
            sql: r#"DELETE FROM "blog""#.into(),
            elapsed: Duration::from_micros(500),
            failed: false,
            expected: false,
        }],
        issues: Vec::new(),
    };
    let printed = result.to_string();
    for (key, value) in [("NO_COLOR", before.0), (TEST_COLOR_ENV, before.1)] {
        match value {
            Some(value) => set_env(key, &value),
            None => del_env(key),
        }
    }
    printed
}

fn is_colored(printed: &str) -> bool {
    printed.contains('\u{1b}')
}

#[test]
#[serial]
fn the_console_of_runique_test_turns_the_colors_on_without_a_terminal() {
    for forced in ["1", ""] {
        let printed = printed_with(None, Some(forced));
        assert!(is_colored(&printed), "forced = {forced:?}: {printed:?}");
        assert!(printed.contains("\u{1b}[1;36m"), "{printed:?}");
    }
}

#[test]
#[serial]
fn no_color_wins_even_when_the_console_asks_for_colors() {
    for no_color in ["1", ""] {
        let printed = printed_with(Some(no_color), Some("1"));
        assert!(
            !is_colored(&printed),
            "NO_COLOR = {no_color:?}: {printed:?}"
        );
        // The trace is still printed, only without codes.
        assert!(printed.contains(r#"DELETE FROM "blog""#), "{printed:?}");
    }
}

#[test]
#[serial]
fn without_either_variable_the_colors_follow_the_terminal() {
    let printed = printed_with(None, None);
    assert_eq!(
        is_colored(&printed),
        std::io::stdout().is_terminal(),
        "{printed:?}"
    );
}

#[test]
#[serial]
fn no_color_alone_keeps_the_colors_off_whatever_the_terminal() {
    let printed = printed_with(Some("1"), None);
    assert!(!is_colored(&printed), "{printed:?}");
}
