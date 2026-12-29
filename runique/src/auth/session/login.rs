//! Signing in, and reading who is signed in.

use chrono::Utc;
use tower_sessions::{Expiry, Session};

use super::{lifetime::auth_session_ttl_secs, logout::logout};
use crate::{
    auth::{
        constants::{SESSION_USER_ID_KEY, SESSION_VERSION_KEY},
        session::store::RuniqueSessionStore,
        user::runique_user::RuniqueUser,
    },
    schema::pk_type::{Pk, copy_pk},
    security::csrf::rotate_csrf_token,
    translation::{t, tf},
};

#[cfg(test)]
#[path = "tests/session_version_tests.rs"]
mod session_version_tests;

// ═══════════════════════════════════════════════════════════════
// Session helpers
// ═══════════════════════════════════════════════════════════════

/// Checks if the user is authenticated.
pub async fn is_authenticated(session: &Session) -> bool {
    session
        .get::<Pk>(SESSION_USER_ID_KEY)
        .await
        .inspect_err(|error| crate::log::session::account_not_read(error))
        .ok()
        .flatten()
        .is_some()
}

/// The id the session was signed in with, for the middlewares that reload
/// the account. Handlers read `request.user`, the account as the database has it.
pub(crate) async fn get_user_id(session: &Session) -> Option<Pk> {
    session
        .get::<Pk>(SESSION_USER_ID_KEY)
        .await
        .inspect_err(|error| crate::log::session::account_not_read(error))
        .ok()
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

    crate::log::auth::signed_in(
        &user_id,
        username,
        is_superuser,
        exclusive,
        db_store.is_some(),
    );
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

    match db_store {
        Some(store) => persist_login(session, store, user_id, exclusive, ttl_secs).await,
        None => Ok(()),
    }
}

/// Writes the row of the session just opened, then closes the account's other
/// ones when `exclusive` asks for it.
async fn persist_login(
    session: &Session,
    store: &RuniqueSessionStore,
    user_id: Pk,
    exclusive: ExclusiveLogin,
    ttl_secs: i64,
) -> Result<(), LoginError> {
    // cycle_id() (session fixation protection) invalidates the current ID and defers
    // generating the new one until the next save(). Without this explicit save(),
    // session.id() == None here → empty cookie_id → collision on the unique constraint
    // eihwaz_sessions_cookie_id_key from the second login on.
    session.save().await?;

    let Some(cookie_id) = session.id().map(|id| id.to_string()) else {
        crate::log::session::session_id_unavailable(&user_id);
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
        .inspect_err(|error| crate::log::session::session_not_saved(error))
        .ok();

    if exclusive == ExclusiveLogin::Off {
        return Ok(());
    }
    let closed = store.invalidate_other_sessions(user_id, &cookie_id).await;
    let refused = match &closed {
        Err(error) if exclusive == ExclusiveLogin::Strict => Some(error.to_string()),
        _ => None,
    };
    closed
        .inspect_err(|error| crate::log::session::other_sessions_not_closed(error))
        .ok();
    match refused {
        Some(reason) => {
            close_refused_login(session, store, &cookie_id).await;
            Err(LoginError::Session(tower_sessions::session::Error::Store(
                tower_sessions::session_store::Error::Backend(reason),
            )))
        }
        None => Ok(()),
    }
}

/// `Strict` promised a single session: the one just opened is closed too. Not
/// through `logout`, which stops at the first refusal of the store — the very
/// case here. `flush` empties this request's session before it asks the store
/// anything.
async fn close_refused_login(session: &Session, store: &RuniqueSessionStore, cookie_id: &str) {
    store
        .delete(cookie_id)
        .await
        .inspect_err(|error| crate::log::session::refused_login_row_not_deleted(error))
        .ok();
    session
        .flush()
        .await
        .inspect_err(|error| crate::log::session::refused_login_not_closed(error))
        .ok();
}

/// Renews the session id. A store failure is logged on `session.store`
/// (`WARN` when that channel is off) and tried once more. The second failure
/// is returned: the caller must not attach an account to the id that stayed.
async fn cycle_session_id(session: &Session) -> Result<(), tower_sessions::session::Error> {
    if let Err(error) = session.cycle_id().await {
        crate::log::session::session_id_not_renewed(&error);
        if let Err(error) = session.cycle_id().await {
            crate::log::session::session_id_not_renewed(&error);
            return Err(error);
        }
    }
    Ok(())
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
#[path = "tests/cycle_session_id_tests.rs"]
mod cycle_session_id_tests;

#[cfg(test)]
#[path = "tests/login_error_tests.rs"]
mod login_error_tests;

/// Logs out a user: removes the memory session and the DB entry if provided.
/// Does nothing when no one is logged in.
/// Whether this session was opened under the account's current version. A
/// session holding none counts as version 0, so it ends with the account's
/// first increase.
pub(crate) async fn session_is_current(session: &Session, user: &impl RuniqueUser) -> bool {
    let opened_at = session
        .get::<i32>(SESSION_VERSION_KEY)
        .await
        .inspect_err(|error| crate::log::session::version_not_read(error))
        .ok()
        .flatten()
        .unwrap_or(0);
    opened_at == user.session_version()
}
