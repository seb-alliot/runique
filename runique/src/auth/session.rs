//! The session mechanics: login, logout, the authenticated session's lifetime and protection.
use std::{panic::Location, sync::OnceLock};

use chrono::Utc;
use tower_sessions::{Expiry, Session};
use tracing::Level;

use crate::{
    auth::{
        constants::{SESSION_ACTIVE_KEY, SESSION_USER_ID_KEY, SESSION_VERSION_KEY},
        user_trait::RuniqueUser,
    },
    log::TraceResult,
    middleware::{security::csrf::rotate_csrf_token, session::session_db::RuniqueSessionStore},
    schema::pk::{Pk, copy_pk},
    translation::{t, tf},
};

/// Default when the builder never set a duration (24h), so `login` never breaks
/// even when called outside a full build (tests, library usage).
const DEFAULT_AUTH_SESSION_TTL_SECS: i64 = 86_400;

/// Lifetime of an authenticated session (cookie AND DB row), in seconds.
/// Set **once** at build time from `MiddlewareStaging.session_duration`
/// (builder `.with_session_duration(...)`). Single source → the cookie, the
/// `eihwaz_sessions` row, and the per-request refresh can no longer diverge.
static AUTH_SESSION_TTL_SECS: OnceLock<i64> = OnceLock::new();

/// Called once at build time. Idempotent. A second call with a **different**
/// value (two apps in the same process) is **logged**, never swallowed.
pub fn set_auth_session_ttl_secs(secs: i64) {
    match AUTH_SESSION_TTL_SECS.get() {
        None => {
            if AUTH_SESSION_TTL_SECS.set(secs).is_err() {
                tracing::warn!(
                    "{}",
                    crate::translation::t(
                        runique_i18n::keys::framework::session::log::AUTH_SESSION_TTL_SET_RACED_BUILD
                    )
                );
            }
        }
        Some(&existing) if existing != secs => {
            tracing::warn!(
                existing,
                attempted = secs,
                "{}",
                crate::translation::t(
                    runique_i18n::keys::framework::session::log::AUTH_SESSION_TTL_ALREADY_SET_DIFFERENT
                )
            );
        }
        Some(_) => {}
    }
}

/// Pure TTL resolution (testable without touching the global).
fn resolve_ttl_secs(configured: Option<i64>) -> i64 {
    configured.unwrap_or(DEFAULT_AUTH_SESSION_TTL_SECS)
}

/// Effective TTL for authenticated sessions (builder value, else default).
fn auth_session_ttl_secs() -> i64 {
    resolve_ttl_secs(AUTH_SESSION_TTL_SECS.get().copied())
}

#[cfg(test)]
mod ttl_tests {
    use tracing_test::traced_test;

    use super::{
        AUTH_SESSION_TTL_SECS, DEFAULT_AUTH_SESSION_TTL_SECS, auth_session_ttl_secs,
        resolve_ttl_secs, set_auth_session_ttl_secs,
    };

    // Set once, the duration never changes: one that differs is told in the
    // journal, the same one again is not.
    #[traced_test]
    #[test]
    fn a_second_duration_changes_nothing_and_only_one_that_differs_is_logged() {
        // Whoever set it first in this process, it is set from here on.
        set_auth_session_ttl_secs(DEFAULT_AUTH_SESSION_TTL_SECS);
        let recorded = auth_session_ttl_secs();
        let logged = |attempted: i64| {
            let word = format!("attempted={attempted}");
            let found = std::cell::Cell::new(false);
            logs_assert(|lines: &[&str]| {
                found.set(
                    lines
                        .iter()
                        .any(|line| line.split_whitespace().any(|part| part == word)),
                );
                Ok(())
            });
            found.get()
        };

        set_auth_session_ttl_secs(recorded);
        assert!(!logged(recorded), "the same duration again");

        set_auth_session_ttl_secs(recorded + 1);
        assert!(logged(recorded + 1), "another duration");
        assert_eq!(auth_session_ttl_secs(), recorded);
    }

    // Process-wide and set once: the default is the value given, so no other
    // test of this process signs in with another lifetime.
    #[test]
    fn the_duration_given_at_build_time_is_the_one_a_sign_in_reads() {
        set_auth_session_ttl_secs(DEFAULT_AUTH_SESSION_TTL_SECS);
        let recorded = AUTH_SESSION_TTL_SECS.get().copied();
        assert!(recorded.is_some(), "nothing recorded");
        assert_eq!(Some(auth_session_ttl_secs()), recorded);
    }

    #[test]
    fn ttl_uses_builder_value_else_default() {
        // Builder set a duration → use it as-is (cookie + DB stay aligned).
        assert_eq!(resolve_ttl_secs(Some(172_800)), 172_800);
        // No builder → explicit 24h default, never 0/a panic.
        assert_eq!(resolve_ttl_secs(None), DEFAULT_AUTH_SESSION_TTL_SECS);
        assert_eq!(DEFAULT_AUTH_SESSION_TTL_SECS, 86_400);
    }
}

#[cfg(test)]
mod session_version_tests {
    use std::sync::Arc;

    use tower_sessions::{MemoryStore, Session};

    use super::{SESSION_VERSION_KEY, session_is_current};
    use crate::{auth::user_trait::RuniqueUser, schema::pk::Pk};

    struct Account(Option<i32>);

    impl RuniqueUser for Account {
        fn user_id(&self) -> Pk {
            Pk::default()
        }
        fn username(&self) -> &str {
            "account"
        }
        fn email(&self) -> &str {
            "account@example.com"
        }
        fn is_active(&self) -> bool {
            true
        }
        fn is_superuser(&self) -> bool {
            false
        }
        fn session_version(&self) -> i32 {
            self.0.unwrap_or_default()
        }
    }

    /// A session opened at `version`, or holding none.
    async fn session(version: Option<i32>) -> Session {
        let session = Session::new(None, Arc::new(MemoryStore::default()), None);
        if let Some(version) = version {
            session.insert(SESSION_VERSION_KEY, version).await.unwrap();
        }
        session
    }

    #[tokio::test]
    async fn a_session_is_current_only_at_the_accounts_version() {
        let opened = session(Some(3)).await;
        assert!(session_is_current(&opened, &Account(Some(3))).await);
        assert!(
            !session_is_current(&opened, &Account(Some(4))).await,
            "older"
        );
        assert!(
            !session_is_current(&opened, &Account(Some(2))).await,
            "newer"
        );
    }

    /// A session opened before the column existed lives until the first increase.
    #[tokio::test]
    async fn a_session_without_a_version_ends_with_the_first_increase() {
        let opened = session(None).await;
        assert!(session_is_current(&opened, &Account(Some(0))).await);
        assert!(!session_is_current(&opened, &Account(Some(1))).await);
    }

    #[tokio::test]
    async fn a_user_type_that_declares_no_version_closes_nothing() {
        struct Minimal;
        impl RuniqueUser for Minimal {
            fn user_id(&self) -> Pk {
                Pk::default()
            }
            fn username(&self) -> &str {
                "minimal"
            }
            fn email(&self) -> &str {
                "minimal@example.com"
            }
            fn is_active(&self) -> bool {
                true
            }
            fn is_superuser(&self) -> bool {
                false
            }
        }
        assert_eq!(Minimal.session_version(), 0);
        assert!(session_is_current(&session(None).await, &Minimal).await);
    }
}

// ═══════════════════════════════════════════════════════════════
// Session helpers
// ═══════════════════════════════════════════════════════════════

/// Checks if the user is authenticated.
pub async fn is_authenticated(session: &Session) -> bool {
    session
        .get::<Pk>(SESSION_USER_ID_KEY)
        .await
        .trace(
            crate::log::log_level!(session.store),
            runique_i18n::keys::framework::session::log::READ_ACCOUNT,
        )
        .flatten()
        .is_some()
}

/// The id the session was signed in with, for the middlewares that reload
/// the account. Handlers read `request.user`, the account as the database has it.
pub(crate) async fn get_user_id(session: &Session) -> Option<Pk> {
    session
        .get::<Pk>(SESSION_USER_ID_KEY)
        .await
        .trace(
            crate::log::log_level!(session.store),
            runique_i18n::keys::framework::session::log::READ_ACCOUNT,
        )
        .flatten()
}

// ═══════════════════════════════════════════════════════════════
// Unified Login
// ═══════════════════════════════════════════════════════════════

/// Logs in a user: stores their id in the session (and renews the session id
/// and the CSRF token). Their name, rights and account state are read from the
/// database on each request (`request.user`), not stored here.
///
/// Refuses an account that may not sign in (`can_sign_in()`: inactive, or never
/// activated) with [`LoginError::CannotSignIn`], writing nothing. The account
/// must come from the server (`authenticate_user`, an account just created or
/// activated), never from an id taken from the request.
///
/// If `db_store` is provided, persists the session in DB (multi-device).
/// `exclusive` says what happens to the account's other sessions
/// ([`ExclusiveLogin`]); `true` and `false` still work, as `On` and `Off`.
///
/// ```rust,ignore
/// login(&session, &user, None, false).await?;
/// ```
pub async fn login(
    session: &Session,
    user: &impl RuniqueUser,
    db_store: Option<&RuniqueSessionStore>,
    exclusive: impl Into<ExclusiveLogin>,
) -> Result<(), LoginError> {
    // Checked here whatever the path: a session is never opened for an inactive
    // or never-activated account, even one loaded without `authenticate_user`.
    if !user.can_sign_in() {
        return Err(LoginError::CannotSignIn);
    }
    let exclusive = exclusive.into();
    let user_id = user.user_id();
    let username = user.username();
    let is_superuser = user.is_superuser();

    // Another account signed in on this browser is logged out first. If that
    // fails its row survives, and with it any stolen copy of its cookie: the
    // new sign-in is refused rather than leave it alive.
    let existing_id: Option<_> = session
        .get::<Pk>(SESSION_USER_ID_KEY)
        .await
        .map_err(LoginError::Session)?;
    let is_privilege_elevation = existing_id.as_ref() != Some(&user_id);
    if let Some(existing) = existing_id
        && existing != user_id
    {
        logout(session, db_store)
            .await
            .map_err(LoginError::Session)?;
    }

    // Rotate the session ID on any privilege elevation (anonymous → auth, or user switch).
    // Prevents session fixation: an attacker who planted a session ID cannot reuse it after login.
    // One retry covers a brief store failure. A second failure stops the login
    // before the account id is written onto the old cookie.
    if is_privilege_elevation {
        cycle_session_id(session).await?;
        // The CSRF token has to go with the old session id: whoever planted
        // the anonymous session knows its token too.
        rotate_csrf_token(session).await?;
    }

    if let Some(level) = crate::log::log_level!(auth.login) {
        crate::runique_log!(
            level,
            user_id = %user_id,
            username = %username,
            is_superuser,
            exclusive = ?exclusive,
            db_persist = db_store.is_some(),
            "login"
        );
    }
    // The id alone: the account (name, rights) is read from the database on
    // every request, a copy here would outlive a change.
    session
        .insert(SESSION_VERSION_KEY, user.session_version())
        .await?;
    session
        .insert(SESSION_USER_ID_KEY, copy_pk(&user_id))
        .await?;

    // Promote the session TTL to the authenticated duration on the login request
    // itself, so the first persisted row already carries the long expiry instead of
    // the 5-min anonymous window. The ttl-upgrade middleware only kicks in from the
    // next request; without this, a restart in that first window logs the user out.
    let ttl_secs = auth_session_ttl_secs();
    session.set_expiry(Some(Expiry::OnInactivity(
        tower_sessions::cookie::time::Duration::seconds(ttl_secs),
    )));

    // DB persistence
    if let Some(store) = db_store {
        // cycle_id() (session fixation protection) invalidates the current ID and defers
        // generating the new one until the next save(). Without this explicit save(),
        // session.id() == None here → empty cookie_id → collision on the unique constraint
        // eihwaz_sessions_cookie_id_key from the second login on.
        session.save().await?;

        let Some(cookie_id) = session.id().map(|id| id.to_string()) else {
            crate::runique_log!(
                Level::WARN,
                user_id = %user_id,
                "session id unavailable after save — skipping DB persistence"
            );
            return Ok(());
        };
        let session_id = uuid::Uuid::new_v4().to_string();
        let expires_at = Utc::now()
            .naive_utc()
            .checked_add_signed(chrono::Duration::seconds(ttl_secs))
            .unwrap_or_else(|| Utc::now().naive_utc());

        store
            .create(&cookie_id, copy_pk(&user_id), &session_id, expires_at)
            .await
            .trace_or(
                crate::log::log_level!(session.store),
                Level::WARN,
                runique_i18n::keys::framework::session::log::PERSIST_TO_DB,
            );

        if exclusive != ExclusiveLogin::Off {
            let closed = store.invalidate_other_sessions(user_id, &cookie_id).await;
            let refused = match &closed {
                Err(error) if exclusive == ExclusiveLogin::Strict => Some(error.to_string()),
                _ => None,
            };
            closed.trace_or(
                crate::log::log_level!(session.exclusive_login),
                Level::WARN,
                runique_i18n::keys::framework::session::log::INVALIDATE_OTHERS_EXCLUSIVE,
            );
            if let Some(reason) = refused {
                // `Strict` promised a single session: the one just opened is
                // closed too. Not through `logout`, which stops at the first
                // refusal of the store — the very case here. `flush` empties
                // this request's session before it asks the store anything.
                let level = crate::log::log_level!(session.store);
                store.delete(&cookie_id).await.trace_or(
                    level,
                    Level::WARN,
                    runique_i18n::keys::framework::session::log::DELETE_REFUSED_EXCLUSIVE_ROW,
                );
                session.flush().await.trace_or(
                    level,
                    Level::WARN,
                    runique_i18n::keys::framework::session::log::CLOSE_REFUSED_EXCLUSIVE,
                );
                return Err(LoginError::Session(tower_sessions::session::Error::Store(
                    tower_sessions::session_store::Error::Backend(reason),
                )));
            }
        }
    }

    Ok(())
}

/// Renews the session id. A store failure is logged on `session.store`
/// (`WARN` when that channel is off) and tried once more. The second failure
/// is returned: the caller must not attach an account to the id that stayed.
async fn cycle_session_id(session: &Session) -> Result<(), tower_sessions::session::Error> {
    let level = crate::log::log_level!(session.store);
    if let Err(error) = session.cycle_id().await {
        log_cycle_id_failure(level, &error);
        if let Err(error) = session.cycle_id().await {
            log_cycle_id_failure(level, &error);
            return Err(error);
        }
    }
    Ok(())
}

#[track_caller]
fn log_cycle_id_failure(level: Option<Level>, error: &impl std::fmt::Debug) {
    let loc = Location::caller();
    crate::runique_log!(
        level.unwrap_or(Level::WARN),
        error = ?error,
        at = %loc,
        "cycle session id (session fixation protection)"
    );
}

/// What a sign-in does to the account's other sessions (other devices).
/// `Strict` is `On`, harder: both close them, only `Strict` refuses the
/// sign-in when closing them failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExclusiveLogin {
    /// The other sessions stay open.
    Off,
    /// The other sessions are closed. If the store refuses, it is logged and
    /// the sign-in goes on.
    On,
    /// The other sessions are closed. If the store refuses, the sign-in is
    /// refused with [`LoginError::Session`] and its own session closed.
    Strict,
}

impl From<bool> for ExclusiveLogin {
    fn from(exclusive: bool) -> Self {
        if exclusive { Self::On } else { Self::Off }
    }
}

/// Why [`login`] opened no session.
#[derive(Debug)]
pub enum LoginError {
    /// The account may not sign in (`can_sign_in()` is false: inactive, or never
    /// activated). Nothing was written to the session.
    CannotSignIn,
    /// The session store refused the write.
    Session(tower_sessions::session::Error),
}

impl std::fmt::Display for LoginError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CannotSignIn => f.write_str(&t(
                runique_i18n::keys::framework::auth::error::LOGIN_CANNOT_SIGN_IN,
            )),
            Self::Session(e) => f.write_str(&tf(
                runique_i18n::keys::framework::auth::error::LOGIN_SESSION_FAILED,
                &[e],
            )),
        }
    }
}

impl std::error::Error for LoginError {}

impl From<tower_sessions::session::Error> for LoginError {
    fn from(e: tower_sessions::session::Error) -> Self {
        Self::Session(e)
    }
}

#[cfg(test)]
mod cycle_session_id_tests {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    use async_trait::async_trait;
    use tower_sessions::{
        Session, SessionStore,
        session::{Id, Record},
        session_store,
    };
    use tracing_test::traced_test;

    use super::cycle_session_id;

    /// A store that refuses to forget an id, `refusals` times.
    #[derive(Debug)]
    struct Refusing {
        refusals: AtomicUsize,
    }

    #[async_trait]
    impl SessionStore for Refusing {
        async fn save(&self, _record: &Record) -> session_store::Result<()> {
            Ok(())
        }

        async fn load(&self, _id: &Id) -> session_store::Result<Option<Record>> {
            Ok(None)
        }

        async fn delete(&self, _id: &Id) -> session_store::Result<()> {
            let left = self.refusals.load(Ordering::SeqCst);
            if left == 0 {
                return Ok(());
            }
            self.refusals.store(left - 1, Ordering::SeqCst);
            Err(session_store::Error::Backend("refused".into()))
        }
    }

    fn session(refusals: usize) -> Session {
        let store = Refusing {
            refusals: AtomicUsize::new(refusals),
        };
        Session::new(None, Arc::new(store), None)
    }

    /// How many lines of the journal tell a failed renewal.
    fn renewals_logged(lines: &[&str]) -> usize {
        lines
            .iter()
            .filter(|line| line.contains("cycle session id"))
            .count()
    }

    #[traced_test]
    #[tokio::test]
    async fn one_refusal_is_logged_once_and_the_id_is_renewed() {
        assert!(cycle_session_id(&session(1)).await.is_ok());
        logs_assert(|lines: &[&str]| match renewals_logged(lines) {
            1 => Ok(()),
            n => Err(format!("{n} lines")),
        });
    }

    #[traced_test]
    #[tokio::test]
    async fn two_refusals_are_logged_twice_and_the_failure_is_given_back() {
        assert!(cycle_session_id(&session(2)).await.is_err());
        logs_assert(|lines: &[&str]| match renewals_logged(lines) {
            2 => Ok(()),
            n => Err(format!("{n} lines")),
        });
    }
}

#[cfg(test)]
mod login_error_tests {
    use super::LoginError;

    #[test]
    fn a_refused_sign_in_says_why_and_a_store_failure_names_its_cause() {
        let cannot = LoginError::CannotSignIn.to_string();
        let store = LoginError::Session(tower_sessions::session::Error::Store(
            tower_sessions::session_store::Error::Backend("store down".into()),
        ))
        .to_string();
        assert!(!cannot.is_empty());
        assert_ne!(cannot, store);
        assert!(store.contains("store down"), "{store}");
    }
}

/// Logs out a user: removes the memory session and the DB entry if provided.
/// Does nothing when no one is logged in.
/// Whether this session was opened under the account's current version. A
/// session holding none counts as version 0, so it ends with the account's
/// first increase.
pub(crate) async fn session_is_current(session: &Session, user: &impl RuniqueUser) -> bool {
    let opened_at = session
        .get::<i32>(SESSION_VERSION_KEY)
        .await
        .trace(
            crate::log::log_level!(session.store),
            runique_i18n::keys::framework::session::log::READ_VERSION,
        )
        .flatten()
        .unwrap_or(0);
    opened_at == user.session_version()
}

pub async fn logout(
    session: &Session,
    db_store: Option<&RuniqueSessionStore>,
) -> Result<(), tower_sessions::session::Error> {
    // The password reset page calls this once its transaction committed,
    // often from an anonymous session: flushing it would only throw away its
    // CSRF token, and a form shown again on the same page would then carry a
    // dead one.
    if session.get::<Pk>(SESSION_USER_ID_KEY).await?.is_none() {
        return Ok(());
    }

    if let Some(store) = db_store
        && let Some(cookie_id) = session.id().map(|id| id.to_string())
    {
        store.delete(&cookie_id).await.map_err(|e| {
            tower_sessions::session::Error::Store(tower_sessions::session_store::Error::Backend(
                e.to_string(),
            ))
        })?;
    }

    // Revoke before clearing: `delete()` leaves this request's data alone, so
    // if the store fails the session stays whole, its cookie too, and the user
    // can try again. `flush()` clears first: a failure there would drop the
    // cookie while the row still lets a stolen copy in.
    session.delete().await?;

    // `flush()` empties this request's copy too, the CSRF token with it. It
    // keeps the record's old id though, and the store only picks a new one on
    // a collision; since the CSRF middleware writes a new token before the
    // response leaves, the session would be recreated under the same id.
    // `cycle_id()` gives it a fresh one.
    session.flush().await?;
    session.cycle_id().await
}

/// Protects an anonymous session from cleanup.
pub async fn protect_session(
    session: &Session,
    duration_secs: i64,
) -> Result<(), tower_sessions::session::Error> {
    let protect_until = Utc::now().timestamp().saturating_add(duration_secs);
    session.insert(SESSION_ACTIVE_KEY, protect_until).await
}

/// Removes manual protection from an anonymous session.
pub async fn unprotect_session(session: &Session) -> Result<(), tower_sessions::session::Error> {
    session.remove::<i64>(SESSION_ACTIVE_KEY).await?;
    Ok(())
}
