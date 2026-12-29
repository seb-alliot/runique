//! Automatic TLS certificate provisioning via Let's Encrypt (ACME HTTP-01).
//!
//! Enabled with the `acme` feature. Requires `ACME_ENABLED=true`, `ACME_DOMAIN`, `ACME_EMAIL`.
#![cfg(feature = "acme")]
mod obtain;
pub use obtain::{ChallengeStore, obtain_certificate};

mod renewal;
mod serve;

pub(crate) use serve::run_with_acme;
