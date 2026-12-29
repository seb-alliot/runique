//! `TraceResult`: extension trait to log a swallowed `Result` with the caller's
//! `file:line`, then discard the error.
//!
//! For the code of a project: the lines of Runique itself are written by the
//! functions of `log/themes/`.
//!
//! Replaces silent `.ok()` / `.unwrap_or_default()` on fallible operations:
//!
//! ```rust,ignore
//! // before — silent
//! renderer.render_field(&hp).unwrap_or_default()
//! // after — logs file:line + error if the category is active, else zero cost
//! renderer.render_field(&hp)
//!     .trace_or_default(get_log().forms.as_ref().and_then(|f| f.render), "honeypot render")
//! ```
use std::panic::Location;

use tracing::Level;

use crate::translation::t;

/// Extension trait on `Result` for logging a swallowed error before discarding it,
/// replacing silent `.ok()` / `.unwrap_or_default()` call sites (see module docs).
pub trait TraceResult<T> {
    /// Logs the error (caller `file:line` + `ctx`) at `level` if `Some`, returns `Option<T>`.
    ///
    /// `ctx` is a translation key (`log.*`), resolved only when an error is
    /// logged; a text that matches no key is logged as written.
    #[track_caller]
    fn trace(self, level: Option<Level>, ctx: &'static str) -> Option<T>;

    /// Like [`trace`], but **never silent**: when the category is disabled (`None`),
    /// the error is still logged at `default`. Use only on sites where a silent
    /// failure breaks a security guarantee (session fixation, exclusive login) or
    /// leaves an operational black hole (login not persisted, reset email lost).
    ///
    /// An explicit category level still wins, so the user can raise/lower it globally.
    ///
    /// [`trace`]: TraceResult::trace
    #[track_caller]
    fn trace_or(self, level: Option<Level>, default: Level, ctx: &'static str) -> Option<T>;

    /// Same, but returns `T::default()` instead of `None`.
    #[track_caller]
    fn trace_or_default(self, level: Option<Level>, ctx: &'static str) -> T
    where
        T: Default;
}

impl<T, E: std::fmt::Debug> TraceResult<T> for Result<T, E> {
    #[track_caller]
    fn trace(self, level: Option<Level>, ctx: &'static str) -> Option<T> {
        match self {
            Ok(v) => Some(v),
            Err(e) => {
                if let Some(level) = level {
                    let loc = Location::caller();
                    crate::runique_log!(level, error = ?e, at = %loc, "{}", t(ctx));
                }
                None
            }
        }
    }

    #[track_caller]
    fn trace_or(self, level: Option<Level>, default: Level, ctx: &'static str) -> Option<T> {
        match self {
            Ok(v) => Some(v),
            Err(e) => {
                let loc = Location::caller();
                crate::runique_log!(level.unwrap_or(default), error = ?e, at = %loc, "{}", t(ctx));
                None
            }
        }
    }

    #[track_caller]
    fn trace_or_default(self, level: Option<Level>, ctx: &'static str) -> T
    where
        T: Default,
    {
        match self {
            Ok(v) => v,
            Err(e) => {
                if let Some(level) = level {
                    let loc = Location::caller();
                    crate::runique_log!(level, error = ?e, at = %loc, "{}", t(ctx));
                }
                T::default()
            }
        }
    }
}

#[cfg(test)]
#[path = "tests/trace_ext.rs"]
mod tests;
