//! Password hashing and verification: Argon2, bcrypt, scrypt via `PasswordHasher` trait.
//! Copied from `runique::security::password`: the algorithms, without the
//! application's configuration around them.
mod dummy_hash;
mod hasher;
pub use dummy_hash::dummy_hash;
pub use hasher::{BaseHash, Manual, PasswordHasher};
