//! Limits on automated requests: a rate limit, a hidden field for forms.
pub mod anti_bot;
pub(crate) mod expiring_counters;
pub mod rate_limit;
