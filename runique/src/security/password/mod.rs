//! Password hashing and verification: Argon2, bcrypt, scrypt via `PasswordHasher` trait.
mod config;
mod global;
mod hasher;
mod service;
pub use config::{AutoConfig, External, PasswordConfig, PasswordHandler};
pub use global::{PASSWORD_CONFIG, dummy_hash, hash, password_get, password_init, verify};
pub(crate) use global::{on_blocking_thread, sign_in_dummy_hash};
pub use hasher::{BaseHash, Manual, PasswordHasher};
pub use service::{PasswordService, is_algorithm_current, unusable_hash};

#[cfg(test)]
#[path = "tests/empty_password_tests.rs"]
mod empty_password_tests;

#[cfg(test)]
#[path = "tests/algorithm_trait_tests.rs"]
mod algorithm_trait_tests;
