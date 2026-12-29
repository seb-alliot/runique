//! The hashing algorithms, the costs accepted when verifying a hash, and the
//! `PasswordHasher` trait.
use std::fmt::Debug;

use argon2::{
    Argon2,
    password_hash::{PasswordHasher as _, PasswordVerifier as _, phc::PasswordHash},
};
use bcrypt::{DEFAULT_COST, hash as bcrypt_hash, verify as bcrypt_verify};
use dyn_clone::DynClone;
use scrypt::Scrypt;
use serde::{Deserialize, Serialize};

use super::global::{DUMMY_HASH_BCRYPT, DUMMY_HASH_SCRYPT, dummy_hash, sign_in_dummy_hash};
use crate::translation::{t, tf};

/// `password` hashed by `hash`. An empty password is refused before any
/// hashing; the error of `hash` comes back as the message to show.
fn hashed<E: std::fmt::Display>(
    password: &str,
    hash: impl FnOnce(&str) -> Result<String, E>,
) -> Result<String, String> {
    if password.is_empty() {
        return Err(t(runique_i18n::keys::framework::forms::error::PASSWORD_EMPTY).into_owned());
    }
    hash(password).map_err(|e| {
        tf(
            runique_i18n::keys::framework::forms::error::HASH,
            &[&e.to_string()],
        )
    })
}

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
        hashed(password, |p| {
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
        hashed(password, |p| bcrypt_hash(p, DEFAULT_COST))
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
        hashed(password, |p| {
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
pub(super) fn is_builtin_hash(value: &str) -> bool {
    value.starts_with("$argon2id$")
        || value.starts_with("$argon2i$")
        || value.starts_with("$argon2d$")
        || value.starts_with("$2")
        || value.starts_with("$scrypt$")
}

#[cfg(test)]
#[path = "tests/cost_tests.rs"]
mod cost_tests;
