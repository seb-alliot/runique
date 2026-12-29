//! A refused request, logged.

use crate::translation::t;

/// One line per CSRF refusal, whoever decides it (this middleware, a form,
/// the admin, an upload). Without it, nothing says the token is why a request
/// or a form was turned down. `place` is the path, or the form's name.
#[track_caller]
pub(crate) fn log_refusal(place: &str, reason: &'static str) {
    crate::log::middleware::csrf_refused(place, t(reason));
}

#[cfg(test)]
#[path = "tests/log_refusal_tests.rs"]
mod log_refusal_tests;
