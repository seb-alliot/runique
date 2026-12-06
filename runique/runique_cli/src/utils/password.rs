//! Password hashing and verification — Argon2, bcrypt, scrypt via `PasswordHasher` trait.
//! Copied from `runique::security::password`: the algorithms, without the
//! application's configuration around them.

// === password/hasher.rs ===
// argon2 and scrypt are now both on password-hash 0.6 — a single
// shared set of imports (unlike before: scrypt was stuck on 0.5,
// an incompatible version despite identically named traits/types).
use std::fmt::Debug;

use argon2::{
    Argon2,
    password_hash::{PasswordHasher as _, PasswordVerifier as _, phc::PasswordHash},
};
use bcrypt::{DEFAULT_COST, hash as bcrypt_hash, verify as bcrypt_verify};
use dyn_clone::DynClone;
use runique_i18n::{t, tf};
use scrypt::Scrypt;
use serde::{Deserialize, Serialize};

/// Interface for a custom password hashing algorithm, plugged in via
/// `Manual::Custom`. Implementors must be `Send + Sync + Debug` and cloneable
/// behind a `Box<dyn PasswordHasher>` (via `DynClone`), since the config that
/// holds it is cloned freely.
pub trait PasswordHasher: Send + Sync + DynClone + Debug {
    /// Hashes a plaintext password, returning the encoded string to store.
    fn hash(&self, password: &str) -> Result<String, String>;
    /// Checks a plaintext password against a previously stored hash.
    fn verify(&self, password: &str, hash: &str) -> bool;
    /// Short identifier for the algorithm (e.g. `"argon2"`), for diagnostics.
    fn algorithm_name(&self) -> &str;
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

/// Runs `verify_once(hash)`. If it errors — the hash doesn't even parse — re-runs it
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
    /// Creates a new `BaseHash`. Stateless — equivalent to `Default::default()`.
    pub fn new() -> Self {
        Self
    }

    /// Hashes `password` with the given `algorithm` (or delegates to the
    /// wrapped hasher for `Manual::Custom`). Returns an error if `password` is
    /// empty, or if the underlying algorithm implementation fails.
    pub fn hash(&self, password: &str, algorithm: &Manual) -> Result<String, String> {
        match algorithm {
            Manual::Argon2 => self.hash_argon2(password),
            Manual::Bcrypt => self.hash_bcrypt(password),
            Manual::Scrypt => self.hash_scrypt(password),
            Manual::Custom(hasher) => hasher.hash(password),
        }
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

/// The hashing algorithm of a password.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Manual {
    Argon2,
    Bcrypt,
    Scrypt,
    /// A user-supplied algorithm, plugged in via a [`PasswordHasher`] implementation.
    #[serde(skip)]
    Custom(Box<dyn PasswordHasher>),
}

// Pre-computed dummy hash — used to run a full verify even when the user is not found,
// preventing user enumeration via timing differences (constant-time authentication flow).
static DUMMY_HASH: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    BaseHash::new()
        .hash("__runique_dummy__", &Manual::Argon2)
        .unwrap_or_else(|_| {
            "$argon2id$v=19$m=19456,t=2,p=1$c29tZXNhbHQ$RdescudvJCsgt3ub+b+dWRWJTmaaJObG"
                .to_string()
        })
});

/// Returns a pre-computed dummy hash for constant-time authentication.
/// Always use this when the user is not found — never short-circuit before `verify()`.
#[must_use]
pub fn dummy_hash() -> &'static str {
    &DUMMY_HASH
}

// Dummy hashes for bcrypt/scrypt — used only by `verify_constant_time` to burn the
// same computation time when a stored hash fails to parse for that algorithm.
// Unlike `dummy_hash()` (public, algorithm-agnostic, used for user-enumeration
// defense), these are private: each `verify_*` needs a dummy in its own format.
static DUMMY_HASH_BCRYPT: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    bcrypt_hash("__runique_dummy__", DEFAULT_COST)
        .expect("bcrypt hashing a fixed short string should never fail")
});

static DUMMY_HASH_SCRYPT: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    Scrypt::default()
        .hash_password(b"__runique_dummy__")
        .map(|h| h.to_string())
        .expect("scrypt hashing a fixed short string should never fail")
});

#[cfg(test)]
mod tests {
    use argon2::password_hash::PasswordHasher as _;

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

    /// A real scrypt hash of "secret" at these costs, cheap ones only.
    fn scrypt_real(log_n: u8, r: u32, p: u32) -> String {
        Scrypt::from(scrypt::Params::new(log_n, r, p).unwrap())
            .hash_password(b"secret")
            .unwrap()
            .to_string()
    }

    /// A scrypt hash string naming these costs with the salt and output of a
    /// cheap real one: only parsed, never run.
    fn scrypt_naming(log_n: u8, r: u32, p: u32) -> String {
        let real = scrypt_real(4, 1, 1);
        let parts: Vec<&str> = real.split('$').collect();
        format!("$scrypt$ln={log_n},r={r},p={p}${}${}", parts[3], parts[4])
    }

    fn scrypt_allows(log_n: u8, r: u32, p: u32) -> bool {
        scrypt_cost_allowed(&PasswordHash::new(&scrypt_naming(log_n, r, p)).unwrap())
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
    fn scrypt_costs_at_each_bound_are_allowed() {
        assert!(scrypt_allows(MAX_SCRYPT_LOG_N, MAX_SCRYPT_R, MAX_SCRYPT_P));
        assert!(scrypt_allows(4, 1, 1));
        assert!(scrypt_allows(MAX_SCRYPT_LOG_N, 1, 1));
        assert!(scrypt_allows(4, MAX_SCRYPT_R, 1));
        assert!(scrypt_allows(4, 1, MAX_SCRYPT_P));
    }

    #[test]
    fn scrypt_one_cost_over_its_bound_is_refused_whatever_the_others() {
        let (n, r, p) = (MAX_SCRYPT_LOG_N, MAX_SCRYPT_R, MAX_SCRYPT_P);
        assert!(!scrypt_allows(n + 1, r, p), "memory alone");
        assert!(!scrypt_allows(n, r + 1, p), "block size alone");
        assert!(!scrypt_allows(n, r, p + 1), "lanes alone");
        assert!(!scrypt_allows(n + 1, 1, 1), "memory alone, the others low");
        assert!(
            !scrypt_allows(4, r + 1, 1),
            "block size alone, the others low"
        );
        assert!(!scrypt_allows(4, 1, p + 1), "lanes alone, the others low");
        assert!(!scrypt_allows(n + 1, r + 1, p + 1), "all three");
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
        assert!(!bcrypt_cost_allowed(""));
        assert!(!bcrypt_cost_allowed("$2b$ab$rest"));
    }

    /// A valid hash asking for too much is refused before it runs: the
    /// password is the right one, so a refusal is not a failed check.
    #[test]
    fn a_valid_argon2_hash_asking_for_more_than_allowed_is_never_verified() {
        let base = BaseHash::new();
        let ok_time = argon2_real(8, MAX_ARGON2_T_COST, 1);
        assert!(base.verify("secret", &ok_time), "time at the bound");
        assert!(!base.verify("other", &ok_time), "wrong password");
        let too_long = argon2_real(8, MAX_ARGON2_T_COST + 1, 1);
        assert!(!base.verify("secret", &too_long), "time over the bound");
    }

    #[test]
    fn a_valid_scrypt_hash_asking_for_more_than_allowed_is_never_verified() {
        let base = BaseHash::new();
        let cheap = scrypt_real(4, 1, 1);
        assert!(cheap.starts_with("$scrypt$"), "{cheap}");
        assert!(base.verify("secret", &cheap), "right password");
        assert!(!base.verify("other", &cheap), "wrong password");

        let at_bound = scrypt_real(4, MAX_SCRYPT_R, 1);
        assert!(base.verify("secret", &at_bound), "block size at the bound");
        let too_big = scrypt_real(4, MAX_SCRYPT_R + 1, 1);
        assert!(
            !base.verify("secret", &too_big),
            "block size over the bound"
        );
        let too_wide = scrypt_real(4, 1, MAX_SCRYPT_P + 1);
        assert!(!base.verify("secret", &too_wide), "lanes over the bound");
    }

    #[test]
    fn a_cheap_bcrypt_hash_verifies_the_right_password_only() {
        let hash = bcrypt::hash("secret", 4).unwrap();
        let base = BaseHash::new();
        assert!(base.verify("secret", &hash));
        assert!(!base.verify("other", &hash));
    }

    #[test]
    fn scrypt_hashing_gives_a_verifiable_hash_and_refuses_the_empty_password() {
        let base = BaseHash::new();
        let hash = base.hash("s3cret-pass", &Manual::Scrypt).unwrap();
        assert!(hash.starts_with("$scrypt$"), "{hash}");
        assert!(base.verify("s3cret-pass", &hash));
        assert!(!base.verify("s3cret-pasS", &hash));
        assert!(base.hash("", &Manual::Scrypt).is_err());
    }

    #[test]
    fn the_algorithm_is_read_from_the_prefix_and_nothing_else_is_recognised() {
        let base = BaseHash::new();
        assert_eq!(base.detect_algorithm("$argon2id$v=19$x"), Some("argon2"));
        assert_eq!(base.detect_algorithm("$2b$12$x"), Some("bcrypt"));
        assert_eq!(
            base.detect_algorithm("$scrypt$ln=4,r=1,p=1$x"),
            Some("scrypt")
        );
        assert_eq!(base.detect_algorithm(""), None);
        assert_eq!(base.detect_algorithm("plain-text"), None);
        assert_eq!(base.detect_algorithm("$md5$x"), None);
        assert_eq!(base.detect_algorithm("x$argon2"), None);
    }

    #[test]
    fn an_unrecognised_stored_value_never_verifies() {
        let base = BaseHash::new();
        assert!(!base.verify("secret", ""));
        assert!(!base.verify("secret", "secret"));
        assert!(!base.verify("secret", "$md5$x"));
    }

    #[test]
    fn the_dummy_hash_is_a_real_argon2_hash() {
        let dummy = dummy_hash();
        assert!(dummy.starts_with("$argon2id$"), "{dummy}");
        assert!(PasswordHash::new(dummy).is_ok());
        assert!(BaseHash::new().verify("__runique_dummy__", dummy));
        assert!(!BaseHash::new().verify("secret", dummy));
    }
}
