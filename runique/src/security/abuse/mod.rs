//! Limits on automated requests: a rate limit, a hidden field for forms, a
//! captcha.
pub mod anti_bot;
pub mod captcha;
pub(crate) mod expiring_counters;
pub mod rate_limit;
