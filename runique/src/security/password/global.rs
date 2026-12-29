//! The configuration of the application, and the functions that read it.
use std::sync::{Arc, LazyLock, OnceLock};

use argon2::password_hash::PasswordHasher as _;
use bcrypt::{DEFAULT_COST, hash as bcrypt_hash};
use scrypt::Scrypt;
use tokio::sync::Semaphore;

use super::{
    config::{AutoConfig, PasswordConfig},
    hasher::{BaseHash, Manual},
    service::PasswordService,
};
use crate::security::password::hasher::PasswordHasher;
use crate::translation::{current_lang, t, with_lang};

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
pub(super) static DUMMY_HASH_BCRYPT: LazyLock<String> = LazyLock::new(|| {
    bcrypt_hash("__runique_dummy__", DEFAULT_COST)
        .expect("bcrypt hashing a fixed short string should never fail")
});

pub(super) static DUMMY_HASH_SCRYPT: LazyLock<String> = LazyLock::new(|| {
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
/// Verifies `password` against `hash` using the globally configured
/// [`PasswordConfig`]; shorthand for `PasswordService::new(password_get()).verify(...)`.
#[must_use]
pub fn verify(password: &str, hash: &str) -> bool {
    let svc = PasswordService::new(password_get());
    svc.verify(password, hash)
}

#[cfg(test)]
#[path = "tests/sign_in_dummy_tests.rs"]
mod sign_in_dummy_tests;

#[cfg(test)]
#[path = "tests/blocking_thread_tests.rs"]
mod blocking_thread_tests;
