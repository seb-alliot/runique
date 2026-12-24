//! The signed-in account, read again on every request (slot 57, after the
//! session layer): `CurrentUser` when it may still sign in, the session
//! closed otherwise.
use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use sea_orm::DbErr;
use tower_sessions::Session;
use tracing::Level;

use crate::{
    auth::{
        current_user::CurrentUser,
        permissions::rank::Rang,
        session::{get_user_id, logout, session_is_current},
        user::BuiltinUserEntity,
        user_trait::RuniqueUser,
    },
    log::TraceResult,
    schema::pk::{Pk, copy_pk},
    translation::t,
    utils::aliases::AEngine,
};

/// The account this layer read for the request, still allowed to sign in, its
/// session current; its rights are not loaded. The admin's middlewares take
/// it rather than read the same row again. Private to Runique, unlike the
/// `CurrentUser` extension, which any layer can put.
#[cfg(feature = "admin")]
#[derive(Clone)]
pub(crate) struct AccountRead(pub(crate) CurrentUser);

/// The account behind `user_id` as the database knows it now, its rights not
/// loaded. `None`: it is gone, may no longer sign in, or `session` is
/// outdated. `Err`: the database didn't answer, which says nothing about it.
pub(crate) async fn read_account(
    engine: &AEngine,
    session: &Session,
    user_id: Pk,
) -> Result<Option<CurrentUser>, DbErr> {
    let account = BuiltinUserEntity::lookup_by_id(&engine.db, user_id)
        .await?
        .filter(RuniqueUser::can_sign_in);
    let Some(account) = account else {
        return Ok(None);
    };
    if !session_is_current(session, &account).await {
        return Ok(None);
    }
    Ok(Some(CurrentUser {
        id: copy_pk(&account.id),
        rang: Rang::from(&account),
        username: account.username,
        groupes: Vec::new(),
        droits: Vec::new(),
    }))
}

/// Injects the signed-in user as the database knows them now.
///
/// The session only holds who signed in: the account is read on every request
/// of a signed-in user (one lookup by primary key), so deactivating it, or
/// increasing its `session_version`, applies to the next request: its session
/// is closed and `req.user` is `None`.
/// Groups and rights are not loaded here (`Request::load_user_rights`).
pub(crate) async fn auth_middleware(mut req: Request<Body>, next: Next) -> Response {
    let session = req.extensions().get::<Session>().cloned();
    let engine = req.extensions().get::<AEngine>().cloned();
    if let (Some(session), Some(engine)) = (session, engine)
        && let Some(id) = get_user_id(&session).await
    {
        let account = match read_account(&engine, &session, copy_pk(&id)).await {
            Ok(account) => account,
            // The database didn't answer: that says nothing about the account.
            // Its session is left as it is, and the request waits for better.
            Err(error) => {
                crate::runique_log!(
                    Level::WARN,
                    user_id = %id,
                    error = %error,
                    "{}", t(runique_i18n::keys::framework::auth::log::ACCOUNT_NOT_READ)
                );
                return StatusCode::SERVICE_UNAVAILABLE.into_response();
            }
        };
        match account {
            Some(current_user) => {
                let extensions = req.extensions_mut();
                #[cfg(feature = "admin")]
                extensions.insert(AccountRead(current_user.clone()));
                extensions.insert(current_user);
            }
            None => {
                let db_store = engine.sessions.database.clone();
                // Logged, not fatal: the account is read again on every request and
                // refused here each time, so a row that survives grants nothing.
                logout(&session, db_store.as_deref()).await.trace_or(
                    crate::log::log_level!(session.store),
                    Level::WARN,
                    runique_i18n::keys::framework::session::log::CLOSE_SESSION_INACTIVE_ACCOUNT,
                );
            }
        }
    }
    next.run(req).await
}
