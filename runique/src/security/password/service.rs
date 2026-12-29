//! `PasswordService`: hashes and verifies with one configuration.
use std::fmt::Debug;

use super::{
    config::{AutoConfig, PasswordConfig},
    global::password_get,
    hasher::{BaseHash, Manual, is_builtin_hash},
};
use crate::security::password::hasher::PasswordHasher;
use crate::translation::t;

/// Runtime facade over a [`PasswordConfig`]: hashes/verifies passwords and
/// auto-processes password form fields consistently with the app's chosen mode.
#[derive(Debug)]
pub struct PasswordService {
    pub(crate) config: PasswordConfig,
    hasher: BaseHash,
}

impl PasswordService {
    /// Wraps the given configuration in a new service.
    pub fn new(config: PasswordConfig) -> Self {
        Self {
            config,
            hasher: BaseHash::new(),
        }
    }

    /// Judges a password someone typed by the configured rule: in `Auto`
    /// mode, the `pre_hash_hook`. The forms call it in `finalize` before
    /// hashing; a generated password (an account created by the admin) skips it.
    pub fn check_typed(&self, password: &str) -> Result<(), String> {
        if let PasswordConfig::Auto(config) = &self.config
            && let Some(hook) = &config.pre_hash_hook
        {
            hook(password)?;
        }
        Ok(())
    }

    /// Hashes `password` per the configured mode: Argon2/bcrypt/scrypt (or a
    /// custom `Manual::Custom` hasher) for `Auto`/`Manual`, [`PasswordHandler::transform`]
    /// for `Custom`, and always an error for `Delegated` (no password is ever
    /// hashed when authentication is external). Rejects an empty password in
    /// every mode, and a password that already looks like a hash (prevents
    /// accidental double-hashing).
    pub fn hash(&self, password: &str) -> Result<String, String> {
        if password.is_empty() {
            return Err(
                t(runique_i18n::keys::framework::forms::error::PASSWORD_EMPTY_REFUSED).into_owned(),
            );
        }

        if self.looks_like_hash(password) {
            return Err(
                t(runique_i18n::keys::framework::forms::error::PASSWORD_LOOKS_HASHED).into_owned(),
            );
        }

        match &self.config {
            PasswordConfig::Auto(AutoConfig { algorithm, .. })
            | PasswordConfig::Manual(algorithm) => algorithm.hash(password),
            PasswordConfig::Custom(handler) => handler.transform(password),
            PasswordConfig::Delegated(_) => {
                Err(t(runique_i18n::keys::framework::forms::error::DELEGATED_NO_HASH).into_owned())
            }
        }
    }
    /// Verifies `password` against `hash` per the configured mode: `Auto`/`Manual`
    /// through the algorithm's [`PasswordHasher::verify`] (a custom one alone,
    /// the built-in ones auto-detecting the algorithm from the hash's prefix),
    /// `Custom` delegates to [`PasswordHandler::verify`], and
    /// `Delegated` always returns `false` (no password is ever stored to
    /// compare against when authentication is external).
    #[must_use]
    pub fn verify(&self, password: &str, hash: &str) -> bool {
        match &self.config {
            PasswordConfig::Auto(AutoConfig { algorithm, .. })
            | PasswordConfig::Manual(algorithm) => algorithm.verify(password, hash),
            PasswordConfig::Custom(handler) => handler.verify(password, hash),
            PasswordConfig::Delegated(_) => false,
        }
    }
    /// In `Auto` mode, whether `hash` was produced with the currently
    /// configured algorithm; `false` triggers the rehash at the next sign-in
    /// (see [`crate::auth::authenticate_user`]). Only `false` when that is
    /// certain: a built-in hash ([`BaseHash::detect_algorithm`]) of another
    /// algorithm than the configured one ([`PasswordHasher::algorithm_name`]),
    /// or that a custom algorithm doesn't recognize as its own
    /// ([`PasswordHasher::is_hash`]). Any other value can't be told apart, and
    /// answering `false` would rewrite the password on every sign-in.
    /// Always `true` for `Manual`/`Custom`/`Delegated`.
    #[must_use]
    pub fn is_algorithm_current(&self, hash: &str) -> bool {
        let PasswordConfig::Auto(config) = &self.config else {
            return true;
        };
        let Some(detected) = self.hasher.detect_algorithm(hash) else {
            return true;
        };
        match &config.algorithm {
            Manual::Custom(hasher) => hasher.is_hash(hash),
            built_in => detected == built_in.algorithm_name(),
        }
    }
    /// Whether `value` is a hash of the configured algorithm
    /// ([`PasswordHasher::is_hash`], [`PasswordHandler::is_hash`]; the built-in
    /// prefixes in `Delegated`), used to avoid re-hashing an already-hashed value.
    #[must_use]
    pub fn is_already_hashed(&self, value: &str) -> bool {
        match &self.config {
            PasswordConfig::Auto(AutoConfig { algorithm, .. })
            | PasswordConfig::Manual(algorithm) => algorithm.is_hash(value),
            PasswordConfig::Custom(handler) => handler.is_hash(value),
            PasswordConfig::Delegated(_) => is_builtin_hash(value),
        }
    }

    pub(crate) fn looks_like_hash(&self, value: &str) -> bool {
        value.starts_with("$argon2") || value.starts_with("$2") || value.starts_with("$scrypt")
    }
}

/// The hash of a model read from JSON without one, as a model's own JSON is:
/// no algorithm wrote it, so no password signs in with it.
#[must_use]
pub fn unusable_hash() -> String {
    "!".to_string()
}
/// Whether `hash` was produced with the globally configured algorithm: see
/// [`PasswordService::is_algorithm_current`].
#[must_use]
pub fn is_algorithm_current(hash: &str) -> bool {
    PasswordService::new(password_get()).is_algorithm_current(hash)
}
