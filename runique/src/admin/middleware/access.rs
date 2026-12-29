//! Axum middlewares for the admin space: redirection if not authenticated, permission verification.
use std::sync::Arc;

use axum::{
    Extension,
    extract::{MatchedPath, Request},
    http::{HeaderMap, header},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use sea_orm::DbErr;
use tower_sessions::Session;
use tracing::Level;

use crate::{
    admin::router::routes::AdminState,
    aliases::AEngine,
    auth::{
        permissions::load_rights,
        session::{get_user_id, logout},
        user::current_user::CurrentUser,
    },
    flash::extractor::Message,
    log::TraceResult,
    middleware::session::{AccountRead, read_account},
    schema::pk_type::{Pk, copy_pk},
    translation::t,
};

/// Middleware: admin access required (a rank, or a staff group)
///
/// - No matched route → 404 (passes through, Axum handles it)
/// - Unauthenticated → redirect to `{prefix}/login`
pub(crate) async fn admin_access(
    Extension(admin): Extension<Arc<AdminState>>,
    request: Request,
    next: Next,
) -> Response {
    if request.extensions().get::<MatchedPath>().is_none() {
        return next.run(request).await;
    }
    // `load_admin_user` (outer layer) put the account here only if the
    // database still lets it into the admin.
    let admin_user = request
        .extensions()
        .get::<CurrentUser>()
        .filter(|u| u.can_access_admin())
        .cloned();
    let authed = admin_user.is_some();
    // Trace the admin access gate (rank or staff group), so the
    // most fundamental auth decision — "may this user enter the admin at all" — is
    // visible even on routes that don't run a per-resource access check (dashboard,
    // history). `admin.auth` channel.
    if let Some(level) = crate::log::log_level!(admin.auth) {
        let cu = request
            .extensions()
            .get::<crate::auth::user::current_user::CurrentUser>();
        let path = request
            .extensions()
            .get::<MatchedPath>()
            .map_or("", MatchedPath::as_str);
        crate::runique_log!(
            level,
            path = %path,
            user = cu.map_or("-", |u| u.username.as_str()),
            rang = ?cu.map(|u| u.rang),
            is_staff = cu.is_some_and(CurrentUser::is_staff),
            granted = authed,
            "{}", crate::translation::t(runique_i18n::keys::admin::log::ADMIN_ACCESS_GATE));
    }
    let Some(user) = admin_user else {
        return Redirect::to(&admin.paths.login).into_response();
    };
    let mut request = request;
    request
        .extensions_mut()
        .insert(crate::auth::gate::AdminConstraint(Arc::new(user)));
    next.run(request).await
}

/// Middleware: the signed-in admin as the database knows them now.
///
/// The session only says who signed in. The account's state (active, staff,
/// superuser) and its groups' rights are read here on every admin request, so a
/// change made anywhere (the admin, the CLI, raw SQL, another instance)
/// applies to the very next request. An account that can no longer use the
/// admin has its session closed.
pub(crate) async fn load_admin_user(
    session: Session,
    mut request: Request,
    next: Next,
) -> Response {
    let account = match signed_in_account(&session, &mut request).await {
        Ok(Some(account)) => account,
        // Nobody signed in: an anonymous session of the site stays as it is
        // (`login` renews its id at sign-in).
        Ok(None) => return next.run(request).await,
        Err(refused) => return *refused,
    };
    // Staff access comes from the groups: the account alone can't decide, so
    // the user is built first and judged after.
    match account.user {
        Some(current_user) if current_user.can_access_admin() => {
            request.extensions_mut().insert(current_user);
        }
        // A valid account of the site without admin access, the login page
        // included: back to the site, its session left open.
        Some(current_user) => {
            if let Some(level) = crate::log::log_level!(admin.auth) {
                crate::runique_log!(level, user = %current_user.username, "{}", crate::translation::t(runique_i18n::keys::admin::log::ADMIN_REFUSED_NO_ADMIN_ACCESS_SENT));
            }
            return back_to_the_site(session).await;
        }
        // The account is gone or may no longer sign in: its session ends.
        None => {
            if let Some(level) = crate::log::log_level!(admin.auth) {
                crate::runique_log!(level, user_id = %account.user_id, "{}", crate::translation::t(runique_i18n::keys::admin::log::ADMIN_ACCOUNT_GONE_INACTIVE_SESSION_CLOSED));
            }
            let db_store = account.engine.sessions.database.clone();
            // Logged, not fatal: the account is read again on every request and
            // refused here each time, so a row that survives grants nothing.
            logout(&session, db_store.as_deref()).await.trace_or(
                crate::log::log_level!(session.store),
                Level::WARN,
                runique_i18n::keys::framework::session::log::CLOSE_SESSION_CANNOT_SIGN_IN,
            );
        }
    }
    next.run(request).await
}

/// Who the session says is signed in, and their account as the database knows
/// it now: `None` when it is gone or may no longer sign in.
struct SignedInAccount {
    user_id: Pk,
    engine: AEngine,
    user: Option<CurrentUser>,
}

/// Reads the account signed in to `session`, or `None` when nobody is. The
/// error is the answer to give when the database could not be read.
async fn signed_in_account(
    session: &Session,
    request: &mut Request,
) -> Result<Option<SignedInAccount>, Box<Response>> {
    // The app-wide auth middleware already put a `CurrentUser` built from the
    // session: the copy to replace.
    request.extensions_mut().remove::<CurrentUser>();
    let read = request.extensions_mut().remove::<AccountRead>();
    let Some(user_id) = get_user_id(session).await else {
        return Ok(None);
    };
    let Some(engine) = request.extensions().get::<AEngine>().cloned() else {
        return Ok(None);
    };
    match fresh_user(&engine, session, copy_pk(&user_id), read).await {
        Ok(user) => Ok(Some(SignedInAccount {
            user_id,
            engine,
            user,
        })),
        Err(error) => Err(Box::new(account_not_read(user_id, &error))),
    }
}

/// The answer to an account of the site without admin access: back to the
/// site with a notice, its session left open.
async fn back_to_the_site(session: Session) -> Response {
    let notices = Message { session };
    notices
        .error(t(
            runique_i18n::keys::admin::access::error::ACTION_NOT_ALLOWED,
        ))
        .await;
    Redirect::to("/").into_response()
}

/// The account behind `user_id` with its rights: `read`, the one the auth
/// middleware just read for this request, else read here (`read_account`: the
/// middleware may have found it refused without being able to close its session).
async fn fresh_user(
    engine: &AEngine,
    session: &Session,
    user_id: Pk,
    read: Option<AccountRead>,
) -> Result<Option<CurrentUser>, DbErr> {
    let account = match read.filter(|read| read.0.id == user_id) {
        Some(AccountRead(account)) => Some(account),
        None => read_account(engine, session, user_id).await?,
    };
    let Some(mut user) = account else {
        return Ok(None);
    };
    load_rights(&engine.db, &mut user).await;
    Ok(Some(user))
}

/// The answer to a request whose account could not be read: its session is
/// left open, the page asks to come back.
fn account_not_read(user_id: Pk, error: &DbErr) -> Response {
    crate::runique_log!(
        Level::WARN,
        user_id = %user_id,
        error = %error,
        "{}", crate::translation::t(runique_i18n::keys::framework::auth::log::ADMIN_ACCOUNT_NOT_READ)
    );
    axum::http::StatusCode::SERVICE_UNAVAILABLE.into_response()
}

/// Middleware of the routes declared `admin` in `urlpatterns!`: the account and
/// rights read fresh, as on the admin's pages. These routes live at the site's
/// own paths, so nothing here may show the admin's prefix to a stranger or end
/// a site session.
///
/// - Signed in with admin access → the handler.
/// - Signed in without it → `/` with a notice, the session left open.
/// - Anonymous → `/`, or the admin login when the previous page was the
///   admin's own.
pub(crate) async fn declared_route_access(
    Extension(admin): Extension<Arc<AdminState>>,
    session: Session,
    mut request: Request,
    next: Next,
) -> Response {
    let account = match signed_in_account(&session, &mut request).await {
        Ok(account) => account,
        Err(refused) => return *refused,
    };
    match account.and_then(|account| account.user) {
        Some(user) if user.can_access_admin() => {
            request
                .extensions_mut()
                .insert(crate::auth::gate::AdminConstraint(Arc::new(user.clone())));
            request.extensions_mut().insert(user);
            next.run(request).await
        }
        Some(user) => {
            if let Some(level) = crate::log::log_level!(admin.auth) {
                crate::runique_log!(level, user = %user.username, "{}", crate::translation::t(runique_i18n::keys::admin::log::DECLARED_ADMIN_ROUTE_REFUSED_NO_ADMIN));
            }
            back_to_the_site(session).await
        }
        None => {
            let prefix = admin.config.prefix.trim_end_matches('/');
            if came_from_admin(request.headers(), prefix) {
                Redirect::to(&format!("{prefix}/login")).into_response()
            } else {
                Redirect::to("/").into_response()
            }
        }
    }
}

/// Whether the `Referer` is a page under the admin's `prefix`, compared by
/// segment (`/admin` is not `/administrator`). Safe to trust: only someone who
/// already knows the prefix can send one that matches.
fn came_from_admin(headers: &HeaderMap, prefix: &str) -> bool {
    let Some(referer) = headers.get(header::REFERER).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    // `https://host/path?query` → `/path`
    let path = referer
        .split_once("://")
        .and_then(|(_, rest)| rest.find('/').map(|i| &rest[i..]))
        .unwrap_or_default()
        .split(['?', '#'])
        .next()
        .unwrap_or_default();
    !prefix.is_empty()
        && path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

#[cfg(test)]
#[path = "tests/came_from_admin_tests.rs"]
mod came_from_admin_tests;

#[cfg(all(test, feature = "sqlite"))]
#[path = "tests/admin_access_constraint_tests.rs"]
mod admin_access_constraint_tests;

#[cfg(all(test, feature = "sqlite"))]
#[path = "tests/declared_route_constraint_tests.rs"]
mod declared_route_constraint_tests;
