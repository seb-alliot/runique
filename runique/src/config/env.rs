//! Execution environment: `RUNIQUE_ENV`, `DEBUG`, CSS token.
use std::{fmt::Display, str::FromStr, sync::LazyLock};

/// A variable from the environment or `.env`, for the two flags below: a
/// `LazyLock` keeps its first answer, and `main` may ask before
/// `RuniqueConfig::from_env()` has loaded the file.
fn read_after_dotenv(key: &str) -> Option<String> {
    dotenvy::dotenv().ok();
    std::env::var(key).ok()
}

static DEBUG: LazyLock<bool> = LazyLock::new(|| debug_from(read_after_dotenv("DEBUG").as_deref()));

static DEV: LazyLock<bool> =
    LazyLock::new(|| dev_from(read_after_dotenv("RUNIQUE_ENV").as_deref()));

/// Reads a yes/no value, whatever its case and surrounding spaces: `true`,
/// `1`, `yes`, `on` or `false`, `0`, `no`, `off`. `None` for anything else.
///
/// Rust's own `str::parse::<bool>()` only takes `true`/`false` exactly: with it,
/// `ENFORCE_HTTPS=True` was quietly read as the default, and HTTPS wasn't enforced.
#[must_use]
pub fn flag_from(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// The environment variable `key` as it is written, or `default` when it isn't
/// set.
#[must_use]
pub(crate) fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

/// The yes/no environment variable `key` (see [`flag_from`]), or `default` when
/// it isn't set. A value that's neither yes nor no gets a warning and the
/// default, rather than being silently taken for one or the other.
#[must_use]
pub fn env_flag(key: &str, default: bool) -> bool {
    let Ok(raw) = std::env::var(key) else {
        return default;
    };
    flag_from(&raw).unwrap_or_else(|| {
        warn_unreadable(
            key,
            &raw,
            &default,
            runique_i18n::keys::framework::app::log::NOT_YES_NO_VALUE_USING_DEFAULT,
        );
        default
    })
}

/// The number in the environment variable `key`, or `default` when it isn't
/// set. Anything else gets a warning and the default: `PORT=80a` would
/// otherwise start the site on 3000 without a word.
#[must_use]
pub fn env_number<N: FromStr + Display + Copy>(key: &str, default: N) -> N {
    let Ok(raw) = std::env::var(key) else {
        return default;
    };
    raw.trim().parse().unwrap_or_else(|_| {
        warn_unreadable(
            key,
            &raw,
            &default,
            runique_i18n::keys::framework::app::log::NOT_A_NUMBER_USING_DEFAULT,
        );
        default
    })
}

/// Says a value of the `.env` was left aside. The configuration is read before
/// the logs start: the line then goes to the terminal, where a trace would be
/// lost.
fn warn_unreadable(key: &str, value: &str, default: &dyn Display, reason: &'static str) {
    let reason = crate::translation::t(reason);
    if tracing::dispatcher::has_been_set() {
        crate::log::builder::env_value_unreadable(key, value, default, &reason);
    } else {
        eprintln!("{key}={value} : {reason} ({default})");
    }
}

/// A keyword-valued environment variable (`DB_ENGINE=Postgres`,
/// `EMAIL_BACKEND=Console`), trimmed and lowercased so it compares the same
/// way everywhere. Never for secrets, URLs, paths or table names: those are
/// case-sensitive.
#[must_use]
pub fn env_keyword(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|value| value.trim().to_ascii_lowercase())
}

/// Whether a `DEBUG` value turns debug mode on (see [`flag_from`]); unset or
/// unreadable means off.
#[must_use]
pub fn debug_from(value: Option<&str>) -> bool {
    value.and_then(flag_from).unwrap_or(false)
}

/// Whether a `RUNIQUE_ENV` value selects development: `dev`, whatever its case
/// and surrounding spaces. Unset or anything else means production.
#[must_use]
pub fn dev_from(value: Option<&str>) -> bool {
    value.is_some_and(|v| v.trim().eq_ignore_ascii_case("dev"))
}

/// Whether a `RUNIQUE_ENV` value is one of `dev` and `prod`.
#[must_use]
pub fn runique_env_is_known(value: &str) -> bool {
    let value = value.trim();
    value.eq_ignore_ascii_case("dev") || value.eq_ignore_ascii_case("prod")
}

/// Returns `true` when `DEBUG` turns on the detailed error pages and every log
/// channel (see [`debug_from`]). It changes nothing else: use [`is_dev`] for
/// the behaviors that differ between development and production.
///
/// Read once, stored in a `LazyLock`, available everywhere in the framework
/// without passing parameters.
#[must_use]
pub fn is_debug() -> bool {
    *DEBUG
}

/// Returns `true` when `RUNIQUE_ENV=dev` (see [`dev_from`]).
///
/// Read once, stored in a `LazyLock`, available everywhere in the framework
/// without passing parameters.
///
/// # Example
/// ```rust,ignore
/// use runique::prelude::*;
///
/// if is_dev() {
///     println!("Development mode active");
/// }
/// ```
#[must_use]
pub fn is_dev() -> bool {
    *DEV
}

#[cfg(test)]
#[path = "tests/env.rs"]
mod debug_tests;
