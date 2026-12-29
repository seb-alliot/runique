//! `PasswordConfig`: who hashes the passwords, and how.
use std::{fmt::Debug, sync::Arc};

use dyn_clone::DynClone;
use serde::{Deserialize, Serialize};

use super::hasher::{Manual, is_builtin_hash};
use crate::security::password::hasher::PasswordHasher;

/// How the app manages password hashing and verification. Chooses which of
/// [`PasswordService`]'s code paths `hash()`/`verify()`/`auto_process()` take.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum PasswordConfig {
    /// Authentication is delegated to an external provider: Runique never
    /// hashes, stores, or verifies a password itself. `hash()` always errors
    /// and `verify()` always returns `false` in this mode.
    Delegated(External),
    /// Default mode: password fields are hashed automatically during form
    /// processing (see [`PasswordService::auto_process`]), using `AutoConfig`'s algorithm.
    Auto(AutoConfig),
    /// The app calls [`PasswordService::hash`]/[`PasswordService::verify`]
    /// explicitly with the given algorithm, with no automatic hashing on form save.
    Manual(Manual),
    /// Fully custom hashing/verification, delegated to a [`PasswordHandler`] implementation.
    #[serde(skip)]
    Custom(Box<dyn PasswordHandler>),
}

impl Default for PasswordConfig {
    fn default() -> Self {
        Self::Auto(AutoConfig::default())
    }
}

/// External identity provider used with [`PasswordConfig::Delegated`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum External {
    GoogleOAuth,
    Microsoft,
    Apple,
    /// LDAP directory; the string identifies which LDAP configuration to use.
    Ldap(String),
    /// SAML identity provider; the string identifies which SAML configuration to use.
    Saml(String),
    /// Any other OAuth-style provider, described by its own endpoints.
    Custom {
        /// Provider name, for display/diagnostics.
        name: String,
        /// OAuth authorization endpoint.
        authorize_url: String,
        /// OAuth token exchange endpoint.
        token_url: String,
    },
}

type PreHashHook = dyn Fn(&str) -> Result<(), String> + Send + Sync;

/// Settings for [`PasswordConfig::Auto`] mode.
#[derive(Serialize, Deserialize)]
pub struct AutoConfig {
    /// Algorithm used to hash password fields automatically.
    pub algorithm: Manual,
    /// Optional hook run on the plaintext password right before hashing (after
    /// the empty/already-hashed checks). Lets the app enforce custom password
    /// rules (e.g. strength) and reject the value by returning `Err` before it
    /// is ever hashed.
    #[serde(skip)]
    pub pre_hash_hook: Option<Arc<PreHashHook>>,
}

// Manual implementation of Debug and Clone for AutoConfig
impl std::fmt::Debug for AutoConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AutoConfig")
            .field("algorithm", &self.algorithm)
            .field(
                "pre_hash_hook",
                &self.pre_hash_hook.as_ref().map(|_| "Some(Fn)"),
            )
            .finish()
    }
}

impl Clone for AutoConfig {
    fn clone(&self) -> Self {
        Self {
            algorithm: self.algorithm.clone(),
            pre_hash_hook: self.pre_hash_hook.clone(),
        }
    }
}

/// Fully custom password handling, plugged in via [`PasswordConfig::Custom`].
/// [`PasswordService::hash`]/[`PasswordService::verify`] call `transform`/`verify`
/// directly in this mode.
pub trait PasswordHandler: Send + Sync + DynClone {
    /// Short identifier for this handler, for diagnostics.
    fn name(&self) -> &str;
    /// Validates a submitted plaintext value before it is transformed/stored.
    fn validate_input(&self, input: &str) -> Result<(), String>;
    /// Transforms (e.g. hashes) a plaintext value into what gets stored.
    fn transform(&self, input: &str) -> Result<String, String>;
    /// Checks a plaintext value against the stored representation.
    fn verify(&self, input: &str, stored: &str) -> bool;
    /// The stored value a sign-in hands to [`verify`](Self::verify) for an
    /// unknown name, made once and kept. By default this handler's own
    /// transform of a fixed value: the unknown name then takes as long to
    /// refuse as a real account.
    fn dummy_hash(&self) -> Result<String, String> {
        self.transform("__runique_dummy__")
    }
    /// Whether `value` is one of this handler's stored values: a value the
    /// code set that answers `true` is stored as is. By default, the built-in
    /// hash prefixes.
    fn is_hash(&self, value: &str) -> bool {
        is_builtin_hash(value)
    }
    /// See [`PasswordHasher::max_input_len`]. `None` by default: the handler
    /// enforces its own bound in [`validate_input`](Self::validate_input).
    fn max_input_len(&self) -> Option<usize> {
        None
    }
}

dyn_clone::clone_trait_object!(PasswordHandler);

impl Debug for dyn PasswordHandler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PasswordHandler")
            .field("name", &self.name())
            .finish()
    }
}

impl Default for AutoConfig {
    fn default() -> Self {
        Self {
            algorithm: Manual::Argon2,
            pre_hash_hook: None,
        }
    }
}

impl PasswordConfig {
    /// `Auto` mode with the default algorithm (Argon2).
    pub fn auto() -> Self {
        Self::Auto(AutoConfig::default())
    }
    /// The configured algorithm's [`PasswordHasher::max_input_len`]: the longest
    /// password it takes into account, or `None` when it has no such bound.
    /// `None` in `Delegated`, where Runique never hashes.
    #[must_use]
    pub fn max_input_len(&self) -> Option<usize> {
        match self {
            PasswordConfig::Auto(AutoConfig { algorithm, .. })
            | PasswordConfig::Manual(algorithm) => algorithm.max_input_len(),
            PasswordConfig::Custom(handler) => handler.max_input_len(),
            PasswordConfig::Delegated(_) => None,
        }
    }
    /// `Auto` mode using the given algorithm (other `AutoConfig` fields default).
    pub fn auto_with(algorithm: Manual) -> Self {
        Self::Auto(AutoConfig {
            algorithm,
            ..Default::default()
        })
    }
    /// `Manual` mode using the given algorithm.
    pub fn manual(algorithm: Manual) -> Self {
        Self::Manual(algorithm)
    }

    /// `Custom` mode using the given [`PasswordHandler`] implementation.
    pub fn custom<H: PasswordHandler + 'static>(handler: H) -> Self {
        Self::Custom(Box::new(handler))
    }
}
