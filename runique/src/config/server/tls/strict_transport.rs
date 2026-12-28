//! HSTS: the browsers' promise to come back over HTTPS only.
use serde::{Deserialize, Serialize};

use crate::config::env::{env_flag, env_number};

const ONE_YEAR_SECONDS: u64 = 31_536_000;

/// What `Strict-Transport-Security` says, when it is sent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrictTransportConfig {
    /// How long the promise holds, in seconds (env: `HSTS_MAX_AGE`, default:
    /// `31536000`, one year).
    pub max_age_seconds: u64,
    /// It covers the subdomains too (env: `HSTS_INCLUDE_SUBDOMAINS`, default:
    /// `true`): one that isn't on HTTPS can't be reached any more.
    pub include_subdomains: bool,
    /// Asks for the list browsers ship with (env: `HSTS_PRELOAD`, default:
    /// `false`). Leaving that list takes months.
    pub preload: bool,
}

/// Written by hand: a `max-age` of 0 turns HSTS off in browsers.
impl Default for StrictTransportConfig {
    fn default() -> Self {
        Self {
            max_age_seconds: ONE_YEAR_SECONDS,
            include_subdomains: true,
            preload: false,
        }
    }
}

impl StrictTransportConfig {
    /// Reads the `HSTS_*` variables.
    pub fn from_env() -> Self {
        Self {
            max_age_seconds: env_number("HSTS_MAX_AGE", ONE_YEAR_SECONDS),
            include_subdomains: env_flag("HSTS_INCLUDE_SUBDOMAINS", true),
            preload: env_flag("HSTS_PRELOAD", false),
        }
    }

    pub(super) fn header_value(&self) -> String {
        let mut value = format!("max-age={}", self.max_age_seconds);
        if self.include_subdomains {
            value.push_str("; includeSubDomains");
        }
        if self.preload {
            value.push_str("; preload");
        }
        value
    }

    /// `true` when `preload` is asked for with settings the browsers' list
    /// refuses: it wants `includeSubDomains` and a year or more. The header
    /// would do nothing for it, which is worth a warning at startup.
    #[must_use]
    pub fn preload_misconfigured(&self) -> bool {
        self.preload && (!self.include_subdomains || self.max_age_seconds < ONE_YEAR_SECONDS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_says_the_settings() {
        let hsts = StrictTransportConfig {
            max_age_seconds: 15_552_000,
            include_subdomains: false,
            preload: true,
        };
        assert_eq!(hsts.header_value(), "max-age=15552000; preload");
    }

    #[test]
    fn preload_misconfig_detected() {
        let hsts = |include_subdomains, max_age_seconds| StrictTransportConfig {
            max_age_seconds,
            include_subdomains,
            preload: true,
        };
        assert!(hsts(false, ONE_YEAR_SECONDS).preload_misconfigured());
        assert!(!hsts(true, ONE_YEAR_SECONDS).preload_misconfigured());
        assert!(hsts(true, ONE_YEAR_SECONDS - 1).preload_misconfigured());
        assert!(!hsts(true, 2 * ONE_YEAR_SECONDS).preload_misconfigured());
    }
}
