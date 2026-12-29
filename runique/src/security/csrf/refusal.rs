//! A refused request, logged.

use crate::translation::t;

/// One line per CSRF refusal, whoever decides it (this middleware, a form,
/// the admin, an upload). Without it, nothing says the token is why a request
/// or a form was turned down. `at` is the path, or the form's name.
pub(crate) fn log_refusal(at: &str, reason: &'static str) {
    if let Some(level) = crate::log::log_level!(middleware.csrf) {
        crate::runique_log!(
            level,
            at = %at,
            reason = %t(reason),
            "{}",
            t(runique_i18n::keys::framework::csrf::log::REFUSED)
        );
    }
}

#[cfg(test)]
#[path = "tests/log_refusal_tests.rs"]
mod log_refusal_tests;
