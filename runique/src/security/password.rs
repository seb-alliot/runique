//! Password hashing and verification: Argon2, bcrypt, scrypt via `PasswordHasher` trait.
use std::{fmt::Debug, sync::LazyLock};

// === password/hasher.rs ===
// argon2 and scrypt are now both on password-hash 0.6 — a single
// shared set of imports (unlike before: scrypt was stuck on 0.5,
// an incompatible version despite identically named traits/types).
use argon2::{
    Argon2,
    password_hash::{PasswordHasher as _, PasswordVerifier as _, phc::PasswordHash},
};
use bcrypt::{DEFAULT_COST, hash as bcrypt_hash, verify as bcrypt_verify};
use dyn_clone::DynClone;
use scrypt::Scrypt;
use serde::{Deserialize, Serialize};

use crate::{
    forms::FormField,
    translation::{current_lang, t, tf, with_lang},
};

/// A password hashing algorithm: every one Runique hashes, verifies and
/// recognizes passwords with goes through it: the built-in ones ([`Manual`]
/// implements it) and a custom one, plugged in via `Manual::Custom`.
/// Implementors must be `Send + Sync + Debug` and cloneable behind a
/// `Box<dyn PasswordHasher>` (via `DynClone`), since the config that holds it
/// is cloned freely.
pub trait PasswordHasher: Send + Sync + DynClone + Debug {
    /// Hashes a plaintext password, returning the encoded string to store.
    fn hash(&self, password: &str) -> Result<String, String>;
    /// Checks a plaintext password against a previously stored hash. Also
    /// handed values that don't come from [`hash`](Self::hash) (an unknown
    /// name's dummy, a damaged value): must then return `false` without
    /// panicking, in as much time as for a wrong password, comparing in
    /// constant time.
    ///
    /// Plugged in via `Manual::Custom`, it never receives a stored value
    /// starting with `$argon2`, `$2` or `$scrypt` that [`is_hash`](Self::is_hash)
    /// doesn't claim: Runique verifies those itself, so the accounts hashed
    /// before the switch still sign in.
    fn verify(&self, password: &str, hash: &str) -> bool;
    /// Whether `value` is one of this algorithm's hashes: a value the code set
    /// that answers `true` is stored as is, so a plaintext password must never
    /// pass for one.
    ///
    /// Via `Manual::Custom`, it also decides who verifies a stored value
    /// starting with `$argon2`, `$2` or `$scrypt`: claimed, it goes to
    /// [`verify`](Self::verify), and is never rewritten at sign-in; not
    /// claimed, Runique verifies it and, in `Auto`, rewrites it with this
    /// algorithm at the first successful sign-in. The choice rests on the
    /// prefix alone: hashes of this algorithm starting that way must be
    /// claimed, or Runique refuses them.
    fn is_hash(&self, value: &str) -> bool;
    /// The hash a sign-in hands to [`verify`](Self::verify) for an unknown
    /// name, made once and kept. By default this hasher's own hash of a fixed
    /// value: the unknown name then takes as long to refuse as a real account.
    fn dummy_hash(&self) -> Result<String, String> {
        self.hash("__runique_dummy__")
    }
    /// Short identifier for the algorithm (e.g. `"argon2"`), for diagnostics.
    fn algorithm_name(&self) -> &str;
    /// The longest plaintext, in bytes, this algorithm takes into account, or
    /// `None` when it has no such bound. A longer password must be refused
    /// before hashing: past the bound the extra bytes are dropped (bcrypt stops
    /// at 72), so two different passwords would hash to the same value. `None`
    /// for argon2 and scrypt, which read the whole input.
    fn max_input_len(&self) -> Option<usize> {
        None
    }
}

impl Clone for Box<dyn PasswordHasher> {
    fn clone(&self) -> Box<dyn PasswordHasher> {
        dyn_clone::clone_box(&**self)
    }
}

/// Built-in hasher supporting Argon2, bcrypt and Scrypt. The algorithm to use
/// for hashing is passed explicitly (via [`Manual`]); verification instead
/// auto-detects the algorithm from the stored hash's prefix.
#[derive(Debug, Clone)]
pub struct BaseHash;

/// Runs `verify_once(hash)`. If it errors (the hash doesn't even parse), re-runs it
/// against `dummy` to burn the same computation time before returning `false`: a
/// malformed stored hash must not answer faster than a well-formed one with the wrong
/// password, or timing leaks which stored hashes are well-formed (same principle as
/// `dummy_hash()` for user enumeration, applied to the parse step of each algorithm).
// A hash names its own cost, read again at each verification. One asking for
// more than these, beyond the defaults Runique hashes with, is refused before
// running: a crafted one would make a single sign-in spend unbounded memory or time.
const MAX_ARGON2_M_COST_KIB: u32 = 64 * 1024;
const MAX_ARGON2_T_COST: u32 = 8;
const MAX_ARGON2_P_COST: u32 = 4;
const MAX_SCRYPT_LOG_N: u8 = 17;
const MAX_SCRYPT_R: u32 = 8;
const MAX_SCRYPT_P: u32 = 4;
const MAX_BCRYPT_COST: u32 = 14;

fn argon2_cost_allowed(hash: &PasswordHash) -> bool {
    argon2::Params::try_from(hash).is_ok_and(|p| {
        p.m_cost() <= MAX_ARGON2_M_COST_KIB
            && p.t_cost() <= MAX_ARGON2_T_COST
            && p.p_cost() <= MAX_ARGON2_P_COST
    })
}

fn scrypt_cost_allowed(hash: &PasswordHash) -> bool {
    scrypt::Params::try_from(hash).is_ok_and(|p| {
        p.log_n() <= MAX_SCRYPT_LOG_N && p.r() <= MAX_SCRYPT_R && p.p() <= MAX_SCRYPT_P
    })
}

/// `$2b$12$…`: the cost is the two digits after the version.
fn bcrypt_cost_allowed(hash: &str) -> bool {
    hash.get(4..6)
        .and_then(|cost| cost.parse::<u32>().ok())
        .is_some_and(|cost| cost <= MAX_BCRYPT_COST)
}

fn verify_constant_time<E>(
    verify_once: impl Fn(&str) -> Result<bool, E>,
    hash: &str,
    dummy: &str,
) -> bool {
    match verify_once(hash) {
        Ok(matched) => matched,
        Err(_) => {
            let _ = verify_once(dummy);
            false
        }
    }
}

impl BaseHash {
    /// Creates a new `BaseHash`. Stateless, equivalent to `Default::default()`.
    pub fn new() -> Self {
        Self
    }

    /// Hashes `password` with the given `algorithm` (or delegates to the
    /// wrapped hasher for `Manual::Custom`). Returns an error if the algorithm
    /// fails (Argon2, bcrypt and scrypt refuse an empty password; only
    /// [`PasswordService::hash`] refuses it whatever the algorithm).
    pub fn hash(&self, password: &str, algorithm: &Manual) -> Result<String, String> {
        PasswordHasher::hash(algorithm, password)
    }
    /// Verifies `password` against `hash`, auto-detecting the algorithm from
    /// the hash's prefix (`$argon2*`, `$2*` for bcrypt, `$scrypt$`). Returns
    /// `false` for an unrecognized prefix, after an Argon2 check against
    /// `dummy_hash()`. Each algorithm's check runs through
    /// `verify_constant_time`, so a malformed stored hash takes the same time
    /// to reject as a well-formed one with the wrong password.
    #[must_use]
    pub fn verify(&self, password: &str, hash: &str) -> bool {
        if hash.starts_with("$argon2") {
            self.verify_argon2(password, hash)
        } else if hash.starts_with("$2") {
            self.verify_bcrypt(password, hash)
        } else if hash.starts_with("$scrypt") {
            self.verify_scrypt(password, hash)
        } else {
            // Corrupted or plain stored value: burn an Argon2 check like a
            // missing account does, or answering at once tells it apart.
            let _ = self.verify_argon2(password, dummy_hash());
            false
        }
    }
    /// Returns the algorithm name (`"argon2"`, `"bcrypt"` or `"scrypt"`)
    /// inferred from the hash's prefix, or `None` if it matches none of them.
    #[must_use]
    pub fn detect_algorithm(&self, hash: &str) -> Option<&'static str> {
        if hash.starts_with("$argon2") {
            Some("argon2")
        } else if hash.starts_with("$2") {
            Some("bcrypt")
        } else if hash.starts_with("$scrypt") {
            Some("scrypt")
        } else {
            None
        }
    }

    fn hash_argon2(&self, password: &str) -> Result<String, String> {
        // argon2 0.6: `hash_password` generates the salt internally (via `getrandom`),
        // it no longer takes an explicit `SaltString`/RNG.
        crate::utils::hashed(password, |p| {
            Argon2::default()
                .hash_password(p.as_bytes())
                .map(|h| h.to_string())
        })
    }

    fn verify_argon2(&self, password: &str, hash: &str) -> bool {
        verify_constant_time(
            |h| {
                let p = PasswordHash::new(h).map_err(|_| ())?;
                if !argon2_cost_allowed(&p) {
                    return Err(());
                }
                Ok(Argon2::default()
                    .verify_password(password.as_bytes(), &p)
                    .is_ok())
            },
            hash,
            dummy_hash(),
        )
    }

    fn hash_bcrypt(&self, password: &str) -> Result<String, String> {
        crate::utils::hashed(password, |p| bcrypt_hash(p, DEFAULT_COST))
    }

    fn verify_bcrypt(&self, password: &str, hash: &str) -> bool {
        // `bcrypt::verify` only returns `Err` when the hash fails to parse (`split_hash`) —
        // never for a wrong password, which yields `Ok(false)`. Same handling as
        // the other algorithms: burn the same time on a malformed hash.
        verify_constant_time(
            |h| {
                if !bcrypt_cost_allowed(h) {
                    return Err(());
                }
                bcrypt_verify(password, h).map_err(|_| ())
            },
            hash,
            &DUMMY_HASH_BCRYPT,
        )
    }

    fn hash_scrypt(&self, password: &str) -> Result<String, String> {
        // Like argon2 0.6, `hash_password` generates the salt internally (`getrandom`).
        // `Scrypt` 0.12 is no longer a unit struct (private `params` field) — go through `default()`.
        crate::utils::hashed(password, |p| {
            Scrypt::default()
                .hash_password(p.as_bytes())
                .map(|h| h.to_string())
        })
    }

    fn verify_scrypt(&self, password: &str, hash: &str) -> bool {
        verify_constant_time(
            |h| {
                let p = PasswordHash::new(h).map_err(|_| ())?;
                if !scrypt_cost_allowed(&p) {
                    return Err(());
                }
                Ok(Scrypt::default()
                    .verify_password(password.as_bytes(), &p)
                    .is_ok())
            },
            hash,
            &DUMMY_HASH_SCRYPT,
        )
    }
}

impl Default for BaseHash {
    fn default() -> Self {
        Self::new()
    }
}

// === password/config.rs ===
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

/// Hashing algorithm used with [`PasswordConfig::Auto`]/[`PasswordConfig::Manual`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Manual {
    Argon2,
    Bcrypt,
    Scrypt,
    /// A user-supplied algorithm, plugged in via a [`PasswordHasher`] implementation.
    #[serde(skip)]
    Custom(Box<dyn PasswordHasher>),
}

/// The configured algorithm, whichever it is. A built-in one verifies and
/// recognizes the hashes of all three, so an account hashed with another one
/// still signs in (and is rehashed in `Auto`). A custom one verifies its own
/// hashes; a built-in hash it doesn't recognize is still verified by Runique.
impl PasswordHasher for Manual {
    fn hash(&self, password: &str) -> Result<String, String> {
        let base = BaseHash::new();
        match self {
            Manual::Argon2 => base.hash_argon2(password),
            Manual::Bcrypt => base.hash_bcrypt(password),
            Manual::Scrypt => base.hash_scrypt(password),
            Manual::Custom(hasher) => hasher.hash(password),
        }
    }
    fn verify(&self, password: &str, hash: &str) -> bool {
        let base = BaseHash::new();
        match self {
            Manual::Custom(hasher)
                if !hasher.is_hash(hash) && base.detect_algorithm(hash).is_some() =>
            {
                base.verify(password, hash)
            }
            Manual::Custom(hasher) => hasher.verify(password, hash),
            // An unreadable stored value takes as long to refuse as an
            // unknown name: both are checked against the same dummy.
            _ if base.detect_algorithm(hash).is_none() => {
                let _ = base.verify(password, sign_in_dummy_hash());
                false
            }
            _ => base.verify(password, hash),
        }
    }
    fn is_hash(&self, value: &str) -> bool {
        match self {
            Manual::Custom(hasher) => hasher.is_hash(value),
            _ => is_builtin_hash(value),
        }
    }
    fn dummy_hash(&self) -> Result<String, String> {
        match self {
            Manual::Custom(hasher) => hasher.dummy_hash(),
            _ => self.hash("__runique_dummy__"),
        }
    }
    fn algorithm_name(&self) -> &str {
        match self {
            Manual::Argon2 => "argon2",
            Manual::Bcrypt => "bcrypt",
            Manual::Scrypt => "scrypt",
            Manual::Custom(hasher) => hasher.algorithm_name(),
        }
    }
    fn max_input_len(&self) -> Option<usize> {
        match self {
            Manual::Bcrypt => Some(72),
            Manual::Custom(hasher) => hasher.max_input_len(),
            Manual::Argon2 | Manual::Scrypt => None,
        }
    }
}

/// Whether `value` carries one of the built-in hash prefixes
/// (argon2id/argon2i/argon2d, bcrypt `$2*`, scrypt `$scrypt$`).
fn is_builtin_hash(value: &str) -> bool {
    value.starts_with("$argon2id$")
        || value.starts_with("$argon2i$")
        || value.starts_with("$argon2d$")
        || value.starts_with("$2")
        || value.starts_with("$scrypt$")
}

use std::sync::Arc;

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
    /// Builds the form field widget used to render/collect this password.
    fn create_field(&self, name: &str) -> Box<dyn FormField>;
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

// === password/service.rs ===

use crate::forms::{TextField, TextFormat};

/// Runtime facade over a [`PasswordConfig`]: hashes/verifies passwords and
/// auto-processes password form fields consistently with the app's chosen mode.
#[derive(Debug)]
pub struct PasswordService {
    config: PasswordConfig,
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

    /// Processes a password field the application hands it (the forms of
    /// Runique don't call it: they hash in `finalize`). Only acts in `Auto`
    /// mode on a `TextFormat::Password` field. In that case:
    /// an empty value is always rejected;
    /// a value that already carries a recognized hash prefix is left untouched
    /// (idempotent re-save of an unchanged password); a value that merely
    /// *resembles* an unrecognized hash is rejected (prevents a raw value that
    /// happens to collide with a hash prefix from silently overwriting the real
    /// hash); otherwise the optional `pre_hash_hook` runs, then the field's
    /// plaintext value is replaced in place with its hash. No-op outside `Auto` mode.
    pub fn auto_process(&self, field: &mut TextField) -> Result<(), String> {
        match &self.config {
            PasswordConfig::Auto(config) => {
                if field.format != TextFormat::Password {
                    return Ok(());
                }

                let value = &field.base.value;

                if value.is_empty() {
                    return Err(t(
                        runique_i18n::keys::framework::forms::error::PASSWORD_EMPTY_REFUSED,
                    )
                    .into_owned());
                }

                // As in `finalize`: a typed value is hashed whatever it looks like.
                if !field.submitted && self.is_already_hashed(value) {
                    return Ok(());
                }

                if self.looks_like_hash(value) {
                    return Err(tf(
                        runique_i18n::keys::framework::forms::error::FIELD_LOOKS_HASHED,
                        &[&field.base.name],
                    ));
                }

                if let Some(hook) = &config.pre_hash_hook {
                    hook(value)?;
                }

                field.base.value = config.algorithm.hash(value)?;
                Ok(())
            }
            _ => Ok(()),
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

    fn looks_like_hash(&self, value: &str) -> bool {
        value.starts_with("$argon2") || value.starts_with("$2") || value.starts_with("$scrypt")
    }
}

use std::sync::OnceLock;

use tokio::sync::Semaphore;

/// Global password configuration, set once via [`password_init`] and read by
/// [`password_get`] and the free-standing [`hash`]/[`verify`] helpers.
pub static PASSWORD_CONFIG: OnceLock<PasswordConfig> = OnceLock::new();

// Pre-computed dummy hash — used to run a full verify even when the user is not found,
// preventing user enumeration via timing differences (constant-time authentication flow).
static DUMMY_HASH: LazyLock<String> = LazyLock::new(|| {
    BaseHash::new()
        .hash("__runique_dummy__", &Manual::Argon2)
        .unwrap_or_else(|_| {
            "$argon2id$v=19$m=19456,t=2,p=1$c29tZXNhbHQ$RdescudvJCsgt3ub+b+dWRWJTmaaJObG"
                .to_string()
        })
});

/// Returns a pre-computed dummy hash for constant-time authentication.
/// Always use this when the user is not found; never short-circuit before `verify()`.
#[must_use]
pub fn dummy_hash() -> &'static str {
    &DUMMY_HASH
}

// Made once: hashed at each unknown name, it would add a hash to the check
// and set the unknown names apart again.
static SIGN_IN_DUMMY_HASH: OnceLock<Option<String>> = OnceLock::new();

/// The dummy hash a sign-in checks an unknown name against: the configured
/// algorithm's or handler's own `dummy_hash` (another algorithm's would take
/// another time to refuse than a real account); [`dummy_hash`] when it fails,
/// or in `Delegated`.
#[must_use]
pub(crate) fn sign_in_dummy_hash() -> &'static str {
    SIGN_IN_DUMMY_HASH
        .get_or_init(|| configured_dummy_hash(&password_get()))
        .as_deref()
        .unwrap_or_else(dummy_hash)
}

fn configured_dummy_hash(config: &PasswordConfig) -> Option<String> {
    let made = match config {
        PasswordConfig::Auto(AutoConfig { algorithm, .. }) | PasswordConfig::Manual(algorithm) => {
            algorithm.dummy_hash()
        }
        PasswordConfig::Custom(handler) => handler.dummy_hash(),
        PasswordConfig::Delegated(_) => return None,
    };
    made.inspect_err(|error| {
        tracing::error!(error = %error, "{}", t(runique_i18n::keys::framework::auth::log::DUMMY_HASH_FAILED));
    })
    .ok()
}

// Dummy hashes for bcrypt/scrypt — used only by `verify_constant_time` to burn the
// same computation time when a stored hash fails to parse for that algorithm.
// Unlike `dummy_hash()` (public, algorithm-agnostic, used for user-enumeration
// defense), these are private: each `verify_*` needs a dummy in its own format.
static DUMMY_HASH_BCRYPT: LazyLock<String> = LazyLock::new(|| {
    bcrypt_hash("__runique_dummy__", DEFAULT_COST)
        .expect("bcrypt hashing a fixed short string should never fail")
});

static DUMMY_HASH_SCRYPT: LazyLock<String> = LazyLock::new(|| {
    Scrypt::default()
        .hash_password(b"__runique_dummy__")
        .map(|h| h.to_string())
        .expect("scrypt hashing a fixed short string should never fail")
});

/// Registers the global password configuration. A no-op (logged) if called
/// more than once: the first configuration set wins.
pub fn password_init(config: PasswordConfig) {
    if PASSWORD_CONFIG.set(config).is_err()
        && let Some(level) = crate::log::log_level!(auth.password_init)
    {
        crate::runique_log!(
            level,
            "{}",
            crate::translation::t(
                runique_i18n::keys::framework::auth::log::PASSWORD_INIT_CALLED_MULTIPLE_TIMES_INITIAL
            )
        );
    }
}

/// The hash of a model read from JSON without one, as a model's own JSON is:
/// no algorithm wrote it, so no password signs in with it.
#[must_use]
pub fn unusable_hash() -> String {
    "!".to_string()
}

/// Returns the global configuration, defaulting to [`PasswordConfig::auto`] if
/// [`password_init`] was never called.
pub fn password_get() -> PasswordConfig {
    PASSWORD_CONFIG.get_or_init(PasswordConfig::auto).clone()
}

/// How many passwords are hashed or checked at once: one per core. Each one
/// keeps a core busy and holds megabytes of memory, and the threads for
/// blocking work go up to several hundred.
static PASSWORD_SLOTS: LazyLock<Arc<Semaphore>> = LazyLock::new(|| {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    Arc::new(Semaphore::new(cores))
});

/// Runs `work`, a password hashed or checked, on a thread for blocking work:
/// it takes tens of milliseconds, during which a server thread would answer
/// nobody else. The messages keep the visitor's language, the logs the
/// request's span.
pub(crate) async fn on_blocking_thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    // Held by the work, not by the request: a visitor who leaves doesn't stop
    // a hash already started. Never closed, so always obtained.
    let slot = Arc::clone(&PASSWORD_SLOTS).acquire_owned().await.ok();
    let (lang, span) = (current_lang(), tracing::Span::current());
    let done = tokio::task::spawn_blocking(move || {
        let _slot = slot;
        let work = with_lang(lang, async move { span.in_scope(work) });
        tokio::runtime::Handle::current().block_on(work)
    });
    match done.await {
        Ok(result) => result,
        // As if `work` had panicked here: the request ends in a 500.
        Err(error) => std::panic::resume_unwind(error.into_panic()),
    }
}

/// Hashes `password` using the globally configured [`PasswordConfig`];
/// shorthand for `PasswordService::new(password_get()).hash(password)`.
pub fn hash(password: &str) -> Result<String, String> {
    let svc = PasswordService::new(password_get());
    svc.hash(password)
}
/// Whether `hash` was produced with the globally configured algorithm: see
/// [`PasswordService::is_algorithm_current`].
#[must_use]
pub fn is_algorithm_current(hash: &str) -> bool {
    PasswordService::new(password_get()).is_algorithm_current(hash)
}
/// Verifies `password` against `hash` using the globally configured
/// [`PasswordConfig`]; shorthand for `PasswordService::new(password_get()).verify(...)`.
#[must_use]
pub fn verify(password: &str, hash: &str) -> bool {
    let svc = PasswordService::new(password_get());
    svc.verify(password, hash)
}

#[cfg(test)]
mod cost_tests {
    use super::*;

    const OUTPUT: &str = "RdescudvJCsgt3ub+b+dWRWJTmaaJObG";

    /// A hash string naming these costs, never hashed: only parsed.
    fn argon2_naming(m: u32, t: u32, p: u32) -> String {
        format!("$argon2id$v=19$m={m},t={t},p={p}$c29tZXNhbHQ${OUTPUT}")
    }

    fn argon2_allows(m: u32, t: u32, p: u32) -> bool {
        argon2_cost_allowed(&PasswordHash::new(&argon2_naming(m, t, p)).unwrap())
    }

    /// A real hash of "secret" at these costs, cheap ones only.
    fn argon2_real(m: u32, t: u32, p: u32) -> String {
        Argon2::new(
            argon2::Algorithm::Argon2id,
            argon2::Version::V0x13,
            argon2::Params::new(m, t, p, None).unwrap(),
        )
        .hash_password(b"secret")
        .unwrap()
        .to_string()
    }

    #[test]
    fn argon2_costs_at_each_bound_are_allowed() {
        assert!(argon2_allows(
            MAX_ARGON2_M_COST_KIB,
            MAX_ARGON2_T_COST,
            MAX_ARGON2_P_COST
        ));
        assert!(argon2_allows(8, 1, 1));
        assert!(argon2_allows(MAX_ARGON2_M_COST_KIB, 1, 1));
        assert!(argon2_allows(32, MAX_ARGON2_T_COST, 1));
        assert!(argon2_allows(32, 1, MAX_ARGON2_P_COST));
    }

    /// One cost over its bound, the two others within: each alone refuses.
    #[test]
    fn argon2_one_cost_over_its_bound_is_refused_whatever_the_others() {
        let (m, t, p) = (MAX_ARGON2_M_COST_KIB, MAX_ARGON2_T_COST, MAX_ARGON2_P_COST);
        assert!(!argon2_allows(m + 1, t, p), "memory alone");
        assert!(!argon2_allows(m, t + 1, p), "time alone");
        assert!(!argon2_allows(m, t, p + 1), "lanes alone");
        assert!(!argon2_allows(m + 1, 1, 1), "memory alone, the others low");
        assert!(!argon2_allows(8, t + 1, 1), "time alone, the others low");
        assert!(!argon2_allows(40, 1, p + 1), "lanes alone, the others low");
        assert!(!argon2_allows(m + 1, t + 1, p + 1), "all three");
    }

    #[test]
    fn argon2_costs_that_do_not_parse_are_refused() {
        assert!(!argon2_allows(7, 1, 1), "memory under the minimum");
        assert!(!argon2_allows(8, 0, 1), "no pass");
    }

    /// A valid hash asking for too much is refused before it runs: refusing
    /// is not a failed check, the password is the right one.
    #[test]
    fn a_valid_argon2_hash_asking_for_more_than_runique_allows_is_never_verified() {
        let base = BaseHash::new();
        let ok_time = argon2_real(8, MAX_ARGON2_T_COST, 1);
        assert!(base.verify("secret", &ok_time), "time at the bound");
        assert!(!base.verify("other", &ok_time), "wrong password");

        let too_long = argon2_real(8, MAX_ARGON2_T_COST + 1, 1);
        assert!(!base.verify("secret", &too_long), "time over the bound");

        let ok_lanes = argon2_real(8 * MAX_ARGON2_P_COST, 1, MAX_ARGON2_P_COST);
        assert!(base.verify("secret", &ok_lanes), "lanes at the bound");
        let too_wide = argon2_real(8 * (MAX_ARGON2_P_COST + 1), 1, MAX_ARGON2_P_COST + 1);
        assert!(!base.verify("secret", &too_wide), "lanes over the bound");
    }

    #[test]
    fn bcrypt_costs_up_to_the_bound_are_allowed() {
        let hash = |cost: &str| {
            format!("$2b${cost}$abcdefghijklmnopqrstuuABCDEFGHIJKLMNOPQRSTUVWXYZ01234")
        };
        assert!(bcrypt_cost_allowed(&hash("04")));
        assert!(bcrypt_cost_allowed(&hash("12")));
        assert!(bcrypt_cost_allowed(&hash("14")));
        assert!(!bcrypt_cost_allowed(&hash("15")));
        assert!(!bcrypt_cost_allowed(&hash("31")));
        assert!(!bcrypt_cost_allowed(&hash("99")));
    }

    #[test]
    fn a_bcrypt_hash_without_a_readable_cost_is_refused() {
        assert!(!bcrypt_cost_allowed(""));
        assert!(!bcrypt_cost_allowed("$2b$"));
        assert!(!bcrypt_cost_allowed("$2b$1"));
        assert!(!bcrypt_cost_allowed("$2b$ab$rest"));
    }

    /// A real bcrypt hash at the cheapest cost still verifies, the wrong
    /// password still fails: the cost check refuses nothing it should accept.
    #[test]
    fn a_cheap_bcrypt_hash_verifies_the_right_password_only() {
        let hash = bcrypt::hash("secret", 4).unwrap();
        let base = BaseHash::new();
        assert!(base.verify("secret", &hash));
        assert!(!base.verify("other", &hash));
    }
}

#[cfg(test)]
mod empty_password_tests {
    use super::*;

    /// A hasher that accepts anything, the empty password included, so a
    /// refusal can only come from the service's policy.
    #[derive(Debug, Clone)]
    struct Echo;

    impl PasswordHasher for Echo {
        fn hash(&self, password: &str) -> Result<String, String> {
            Ok(format!("echo:{password}"))
        }
        fn verify(&self, password: &str, hash: &str) -> bool {
            hash == format!("echo:{password}")
        }
        fn is_hash(&self, value: &str) -> bool {
            value.starts_with("echo:")
        }
        fn algorithm_name(&self) -> &str {
            "echo"
        }
    }

    fn auto() -> PasswordService {
        PasswordService::new(PasswordConfig::Auto(AutoConfig {
            algorithm: Manual::Custom(Box::new(Echo)),
            pre_hash_hook: None,
        }))
    }

    #[test]
    fn auto_refuses_an_empty_password_before_the_hasher_and_hashes_the_others() {
        assert!(auto().hash("").is_err());
        assert_eq!(auto().hash("pw").unwrap(), "echo:pw");
    }

    #[test]
    fn every_mode_refuses_an_empty_password_even_with_a_hasher_that_takes_it() {
        let manual = PasswordService::new(PasswordConfig::Manual(Manual::Custom(Box::new(Echo))));
        assert!(manual.hash("").is_err());
        assert_eq!(manual.hash("pw").unwrap(), "echo:pw");
        assert!(
            PasswordService::new(PasswordConfig::auto())
                .hash("")
                .is_err()
        );
    }

    #[test]
    fn the_configured_max_input_len_follows_the_algorithm() {
        assert_eq!(PasswordConfig::auto().max_input_len(), None, "argon2");
        assert_eq!(
            PasswordConfig::auto_with(Manual::Bcrypt).max_input_len(),
            Some(72),
            "bcrypt stops at 72 bytes"
        );
        assert_eq!(
            PasswordConfig::Manual(Manual::Scrypt).max_input_len(),
            None,
            "scrypt"
        );
        assert_eq!(
            PasswordConfig::Manual(Manual::Custom(Box::new(Echo))).max_input_len(),
            None,
            "a custom algorithm imposes no bound unless it declares one"
        );
    }

    fn with_rule(minimum: usize) -> PasswordService {
        PasswordService::new(PasswordConfig::Auto(AutoConfig {
            algorithm: Manual::Custom(Box::new(Echo)),
            pre_hash_hook: Some(Arc::new(move |p: &str| {
                if p.chars().count() < minimum {
                    Err("too short".to_string())
                } else {
                    Ok(())
                }
            })),
        }))
    }

    #[test]
    fn a_typed_password_is_judged_by_the_rule_of_the_configuration() {
        let service = with_rule(4);
        assert_eq!(service.check_typed("abc").unwrap_err(), "too short");
        assert!(service.check_typed("abcd").is_ok());
        assert!(service.check_typed("abcdé").is_ok());
    }

    #[test]
    fn without_a_rule_every_typed_password_passes_and_hash_never_runs_it() {
        assert!(auto().check_typed("a").is_ok());
        assert_eq!(with_rule(64).hash("short").unwrap(), "echo:short");
    }

    #[test]
    fn the_rule_belongs_to_auto_mode_only() {
        let manual = PasswordService::new(PasswordConfig::Manual(Manual::Custom(Box::new(Echo))));
        assert!(manual.check_typed("a").is_ok());
    }

    #[test]
    fn auto_process_hashes_a_typed_value_whatever_it_looks_like_and_keeps_a_hash_set_by_code() {
        use crate::forms::FormField;
        let mut typed = crate::forms::fields::TextField::password("pwd");
        typed.set_submitted_value("echo:chosen");
        auto().auto_process(&mut typed).unwrap();
        assert_eq!(typed.value(), "echo:echo:chosen");

        let mut set = crate::forms::fields::TextField::password("pwd");
        set.set_value("echo:chosen");
        auto().auto_process(&mut set).unwrap();
        assert_eq!(set.value(), "echo:chosen");
    }

    #[test]
    fn auto_process_refuses_an_empty_password_field() {
        let mut field = crate::forms::fields::TextField::password("pwd");
        crate::forms::FormField::set_value(&mut field, "");
        assert!(auto().auto_process(&mut field).is_err());
        assert_eq!(crate::forms::FormField::value(&field), "");
    }
}

#[cfg(test)]
mod sign_in_dummy_tests {
    use super::*;

    #[derive(Debug, Clone)]
    struct Tagged;

    impl PasswordHasher for Tagged {
        fn hash(&self, password: &str) -> Result<String, String> {
            Ok(format!("tagged${password}"))
        }
        fn verify(&self, password: &str, hash: &str) -> bool {
            hash == format!("tagged${password}")
        }
        fn is_hash(&self, value: &str) -> bool {
            value.starts_with("tagged$")
        }
        fn algorithm_name(&self) -> &str {
            "tagged"
        }
    }

    #[derive(Debug, Clone)]
    struct Failing;

    impl PasswordHasher for Failing {
        fn hash(&self, _: &str) -> Result<String, String> {
            Err("down".into())
        }
        fn verify(&self, _: &str, _: &str) -> bool {
            false
        }
        fn is_hash(&self, _: &str) -> bool {
            false
        }
        fn algorithm_name(&self) -> &str {
            "failing"
        }
    }

    #[derive(Clone)]
    struct Handler;

    impl PasswordHandler for Handler {
        fn name(&self) -> &str {
            "handler"
        }
        fn create_field(&self, name: &str) -> Box<dyn FormField> {
            Box::new(crate::forms::fields::TextField::password(name))
        }
        fn validate_input(&self, _: &str) -> Result<(), String> {
            Ok(())
        }
        fn transform(&self, input: &str) -> Result<String, String> {
            Ok(format!("handled${input}"))
        }
        fn verify(&self, input: &str, stored: &str) -> bool {
            stored == format!("handled${input}")
        }
    }

    #[test]
    fn a_custom_hasher_makes_its_own_dummy_in_auto_and_manual() {
        for config in [
            PasswordConfig::auto_with(Manual::Custom(Box::new(Tagged))),
            PasswordConfig::manual(Manual::Custom(Box::new(Tagged))),
        ] {
            assert_eq!(
                configured_dummy_hash(&config).as_deref(),
                Some("tagged$__runique_dummy__")
            );
        }
    }

    #[derive(Debug, Clone)]
    struct OwnDummy;

    impl PasswordHasher for OwnDummy {
        fn hash(&self, password: &str) -> Result<String, String> {
            Ok(format!("own${password}"))
        }
        fn verify(&self, password: &str, hash: &str) -> bool {
            hash == format!("own${password}")
        }
        fn is_hash(&self, value: &str) -> bool {
            value.starts_with("own$")
        }
        fn dummy_hash(&self) -> Result<String, String> {
            Ok("own$chosen".into())
        }
        fn algorithm_name(&self) -> &str {
            "own"
        }
    }

    #[test]
    fn a_dummy_chosen_by_the_dev_replaces_the_default_one() {
        assert_eq!(
            configured_dummy_hash(&PasswordConfig::auto_with(Manual::Custom(Box::new(
                OwnDummy
            ))))
            .as_deref(),
            Some("own$chosen")
        );
    }

    #[test]
    fn a_custom_handler_makes_its_own_dummy() {
        assert_eq!(
            configured_dummy_hash(&PasswordConfig::Custom(Box::new(Handler))).as_deref(),
            Some("handled$__runique_dummy__")
        );
    }

    #[test]
    fn a_built_in_algorithm_makes_its_dummy_in_its_own_format() {
        for (config, prefix) in [
            (PasswordConfig::auto(), "$argon2id$"),
            (PasswordConfig::auto_with(Manual::Bcrypt), "$2"),
            (PasswordConfig::manual(Manual::Scrypt), "$scrypt$"),
        ] {
            let dummy = configured_dummy_hash(&config).unwrap();
            assert!(dummy.starts_with(prefix), "{dummy}");
            assert!(!PasswordService::new(config).verify("anything", &dummy));
        }
    }

    #[test]
    fn delegated_keeps_the_argon2_dummy() {
        assert_eq!(
            configured_dummy_hash(&PasswordConfig::Delegated(External::GoogleOAuth)),
            None
        );
    }

    #[test]
    fn a_custom_hasher_that_fails_leaves_the_argon2_dummy() {
        assert_eq!(
            configured_dummy_hash(&PasswordConfig::auto_with(Manual::Custom(Box::new(
                Failing
            )))),
            None
        );
    }

    #[test]
    fn the_sign_in_dummy_follows_the_default_argon2_config() {
        assert!(sign_in_dummy_hash().starts_with("$argon2id$"));
    }
}

#[cfg(test)]
mod algorithm_trait_tests {
    use super::*;

    #[derive(Debug, Clone)]
    struct Tagged;

    impl PasswordHasher for Tagged {
        fn hash(&self, password: &str) -> Result<String, String> {
            Ok(format!("tagged${password}"))
        }
        fn verify(&self, password: &str, hash: &str) -> bool {
            hash == format!("tagged${password}")
        }
        fn is_hash(&self, value: &str) -> bool {
            value.starts_with("tagged$")
        }
        fn algorithm_name(&self) -> &str {
            "tagged"
        }
    }

    #[test]
    fn each_built_in_algorithm_hashes_in_its_own_format() {
        for (algorithm, prefix) in [
            (Manual::Argon2, "$argon2id$"),
            (Manual::Bcrypt, "$2"),
            (Manual::Scrypt, "$scrypt$"),
        ] {
            let hash = algorithm.hash("secret").unwrap();
            assert!(hash.starts_with(prefix), "{hash}");
            assert!(algorithm.verify("secret", &hash));
            assert!(!algorithm.verify("wrong", &hash));
            assert!(algorithm.is_hash(&hash));
        }
    }

    #[test]
    fn a_built_in_algorithm_still_signs_in_the_accounts_of_the_other_two() {
        let bcrypt = Manual::Bcrypt.hash("secret").unwrap();
        let scrypt = Manual::Scrypt.hash("secret").unwrap();
        assert!(Manual::Argon2.verify("secret", &bcrypt));
        assert!(Manual::Argon2.verify("secret", &scrypt));
        assert!(Manual::Argon2.is_hash(&bcrypt));
        assert!(Manual::Argon2.is_hash(&scrypt));
    }

    #[test]
    fn a_built_in_algorithm_takes_neither_a_plaintext_nor_a_custom_hash_for_its_own() {
        for algorithm in [Manual::Argon2, Manual::Bcrypt, Manual::Scrypt] {
            assert!(!algorithm.is_hash("secret"));
            assert!(!algorithm.is_hash("tagged$secret"));
            assert!(!algorithm.is_hash(""));
            assert!(!algorithm.verify("secret", "tagged$secret"));
        }
    }

    #[test]
    fn an_unreadable_stored_value_is_refused_by_every_built_in_algorithm() {
        for algorithm in [Manual::Argon2, Manual::Bcrypt, Manual::Scrypt] {
            assert!(!algorithm.verify("secret", "not-a-hash"));
            assert!(!algorithm.verify("secret", ""));
            assert!(!algorithm.verify("", "secret"));
        }
    }

    #[test]
    fn a_custom_algorithm_answers_for_its_own_hashes() {
        let custom = Manual::Custom(Box::new(Tagged));
        assert_eq!(custom.hash("secret").unwrap(), "tagged$secret");
        assert!(custom.verify("secret", "tagged$secret"));
        assert!(custom.is_hash("tagged$secret"));
        assert_eq!(custom.algorithm_name(), "tagged");
        let argon2 = Manual::Argon2.hash("secret").unwrap();
        assert!(!custom.is_hash(&argon2));
        assert!(!custom.is_hash("secret"));
        assert!(!custom.verify("secret", "secret"));
    }

    #[test]
    fn a_custom_algorithm_still_signs_in_the_accounts_of_the_built_in_ones() {
        let custom = Manual::Custom(Box::new(Tagged));
        for algorithm in [Manual::Argon2, Manual::Bcrypt, Manual::Scrypt] {
            let old = algorithm.hash("secret").unwrap();
            assert!(custom.verify("secret", &old), "{old}");
            assert!(!custom.verify("wrong", &old), "{old}");
        }
    }

    #[test]
    fn the_service_recognizes_the_hashes_of_the_configured_algorithm() {
        let custom =
            PasswordService::new(PasswordConfig::auto_with(Manual::Custom(Box::new(Tagged))));
        assert!(custom.is_already_hashed("tagged$secret"));
        assert!(!custom.is_already_hashed("$2b$12$abc"));
        let argon2 = PasswordService::new(PasswordConfig::auto());
        assert!(argon2.is_already_hashed("$2b$12$abc"));
        assert!(!argon2.is_already_hashed("tagged$secret"));
        let delegated = PasswordService::new(PasswordConfig::Delegated(External::GoogleOAuth));
        assert!(delegated.is_already_hashed("$2b$12$abc"));
        assert!(!delegated.is_already_hashed("secret"));
    }
}

#[cfg(test)]
mod blocking_thread_tests {
    use std::{
        sync::atomic::{AtomicUsize, Ordering},
        time::Duration,
    };

    use super::*;
    use crate::translation::Lang;

    #[tokio::test]
    async fn the_work_leaves_the_server_thread_and_keeps_the_language() {
        let server = std::thread::current().id();
        for lang in [Lang::Fr, Lang::De] {
            let (thread, seen) = with_lang(
                lang,
                on_blocking_thread(|| (std::thread::current().id(), current_lang())),
            )
            .await;
            assert_ne!(thread, server);
            assert_eq!(seen, lang);
        }
    }

    #[tokio::test]
    async fn a_work_that_panics_panics_in_the_request_and_gives_its_slot_back() {
        let failing = tokio::spawn(on_blocking_thread(|| -> () { panic!("bad hasher") }));
        let error = failing.await.unwrap_err();
        assert_eq!(
            error.into_panic().downcast_ref::<&str>(),
            Some(&"bad hasher")
        );
        let cores = std::thread::available_parallelism().unwrap().get();
        for _ in 0..=cores {
            assert_eq!(on_blocking_thread(|| 1).await, 1);
        }
    }

    #[tokio::test]
    async fn no_more_works_at_once_than_cores() {
        let cores = std::thread::available_parallelism().unwrap().get();
        let (running, most) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let works = (0..cores * 3).map(|_| {
            let (running, most) = (Arc::clone(&running), Arc::clone(&most));
            tokio::spawn(on_blocking_thread(move || {
                let now = running.fetch_add(1, Ordering::SeqCst) + 1;
                most.fetch_max(now, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(20));
                running.fetch_sub(1, Ordering::SeqCst);
            }))
        });
        for work in works.collect::<Vec<_>>() {
            work.await.unwrap();
        }
        let most = most.load(Ordering::SeqCst);
        assert!((1..=cores).contains(&most), "{most} at once, {cores} cores");
    }
}
