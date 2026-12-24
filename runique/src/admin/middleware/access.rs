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
    auth::{
        current_user::CurrentUser,
        permissions::load_rights,
        session::{get_user_id, logout},
    },
    flash::extractor::Message,
    log::TraceResult,
    middleware::session::{AccountRead, read_account},
    schema::pk::{Pk, copy_pk},
    translation::t,
    utils::aliases::AEngine,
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
            .get::<crate::auth::current_user::CurrentUser>();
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
    // The app-wide auth middleware already put a `CurrentUser` built from the
    // session — the very copy this middleware exists to replace.
    request.extensions_mut().remove::<CurrentUser>();
    let read = request.extensions_mut().remove::<AccountRead>();
    // Nobody signed in: an anonymous session of the site stays as it is
    // (`login` renews its id at sign-in).
    let Some(user_id) = get_user_id(&session).await else {
        return next.run(request).await;
    };
    let Some(engine) = request.extensions().get::<AEngine>().cloned() else {
        return next.run(request).await;
    };

    // Staff access comes from the groups: the account alone can't decide, so
    // the user is built first and judged after.
    let account = match fresh_user(&engine, &session, copy_pk(&user_id), read).await {
        Ok(account) => account,
        Err(error) => return account_not_read(user_id, &error),
    };
    match account {
        Some(current_user) if current_user.can_access_admin() => {
            request.extensions_mut().insert(current_user);
        }
        // A valid account of the site without admin access, the login page
        // included: back to the site, its session left open.
        Some(current_user) => {
            if let Some(level) = crate::log::log_level!(admin.auth) {
                crate::runique_log!(level, user = %current_user.username, "{}", crate::translation::t(runique_i18n::keys::admin::log::ADMIN_REFUSED_NO_ADMIN_ACCESS_SENT));
            }
            let notices = Message { session };
            notices
                .error(t(
                    runique_i18n::keys::admin::access::error::ACTION_NOT_ALLOWED,
                ))
                .await;
            return Redirect::to("/").into_response();
        }
        // The account is gone or may no longer sign in: its session ends.
        None => {
            if let Some(level) = crate::log::log_level!(admin.auth) {
                crate::runique_log!(level, user_id = %user_id, "{}", crate::translation::t(runique_i18n::keys::admin::log::ADMIN_ACCOUNT_GONE_INACTIVE_SESSION_CLOSED));
            }
            let db_store = engine.sessions.database.clone();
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
    request.extensions_mut().remove::<CurrentUser>();
    let read = request.extensions_mut().remove::<AccountRead>();
    let engine = request.extensions().get::<AEngine>().cloned();
    let user = match (get_user_id(&session).await, engine) {
        (Some(user_id), Some(engine)) => {
            match fresh_user(&engine, &session, copy_pk(&user_id), read).await {
                Ok(user) => user,
                Err(error) => return account_not_read(user_id, &error),
            }
        }
        _ => None,
    };
    match user {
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
            let notices = Message { session };
            notices
                .error(t(
                    runique_i18n::keys::admin::access::error::ACTION_NOT_ALLOWED,
                ))
                .await;
            Redirect::to("/").into_response()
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
mod came_from_admin_tests {
    use axum::http::{HeaderMap, HeaderValue, header};

    use super::came_from_admin;

    fn headers(referer: &'static str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(header::REFERER, HeaderValue::from_static(referer));
        h
    }

    #[test]
    fn an_admin_page_is_recognised() {
        for referer in [
            "https://site.test/secret/admin",
            "https://site.test/secret/admin/",
            "https://site.test/secret/admin/users/list?page=2",
            "http://site.test:8000/secret/admin#top",
        ] {
            assert!(
                came_from_admin(&headers(referer), "/secret/admin"),
                "{referer}"
            );
        }
    }

    #[test]
    fn anything_else_is_not() {
        assert!(!came_from_admin(&HeaderMap::new(), "/secret/admin"));
        for referer in [
            "https://site.test/secret/administrator",
            "https://site.test/secret",
            "https://site.test/",
            "https://site.test",
            "https://site.test/x/secret/admin",
            "https://site.test/?next=/secret/admin",
            "/secret/admin",
        ] {
            assert!(
                !came_from_admin(&headers(referer), "/secret/admin"),
                "{referer}"
            );
        }
    }

    #[test]
    fn an_empty_prefix_never_matches() {
        assert!(!came_from_admin(&headers("https://site.test/"), ""));
    }
}

#[cfg(all(test, feature = "sqlite"))]
mod admin_access_constraint_tests {
    use std::sync::Arc;

    use axum::{
        Extension, Router,
        body::Body,
        extract::Request,
        http::{StatusCode, header},
        middleware::{self, Next},
        routing::get,
    };
    use tower::ServiceExt;

    use super::admin_access;
    use crate::{
        admin::router::routes::AdminState,
        auth::{
            current_user::CurrentUser,
            gate::{AdminConstraint, test_support::fixtures::pk},
            permissions::{Groupe, rank::Rang},
        },
    };

    fn user(rang: Rang, staff_group: bool) -> CurrentUser {
        CurrentUser {
            id: pk(1),
            username: "tester".into(),
            rang,
            groupes: if staff_group {
                vec![Groupe {
                    id: 1,
                    nom: "relecteurs".into(),
                    is_staff: true,
                    permissions: Vec::new(),
                }]
            } else {
                Vec::new()
            },
            droits: Vec::new(),
        }
    }

    async fn state(prefix: &str) -> Extension<Arc<AdminState>> {
        let mut config = crate::admin::config::AdminConfig::new();
        config.prefix = prefix.to_string();
        Extension(Arc::new(AdminState {
            paths: crate::admin::router::AdminPaths::new(&config.prefix),
            sheets: Default::default(),
            config: Arc::new(config),
            login_guard: None,
        }))
    }

    /// What a handler behind `admin_access` sees of the constraint.
    async fn seen(req: Request) -> &'static str {
        if req.extensions().get::<AdminConstraint>().is_some() {
            "constrained"
        } else {
            "free"
        }
    }

    /// `admin_access` as the admin's router mounts it: after a layer that
    /// stands for `load_admin_user` and puts the account (or nothing).
    async fn call(
        router: Router,
        account: Option<CurrentUser>,
        prefix: &str,
        path: &str,
    ) -> (StatusCode, Option<String>, String) {
        let app = router
            .layer(middleware::from_fn(admin_access))
            .layer(middleware::from_fn(move |mut req: Request, next: Next| {
                let account = account.clone();
                async move {
                    if let Some(account) = account {
                        req.extensions_mut().insert(account);
                    }
                    next.run(req).await
                }
            }))
            .layer(state(prefix).await);
        let resp = app
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = resp.status();
        let location = resp
            .headers()
            .get(header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        (status, location, crate::utils::response_text(resp).await)
    }

    /// The account the constraint carries, next to the one of the extension.
    async fn who(req: Request) -> String {
        let carried = req.extensions().get::<AdminConstraint>().map(|c| &c.0);
        let ext = req.extensions().get::<CurrentUser>();
        match (carried, ext) {
            (Some(c), Some(e)) if c.id == e.id && c.username == e.username => {
                format!("{}:{}", c.id, c.username)
            }
            _ => "mismatch".to_string(),
        }
    }

    fn named(name: &str, id: u8, rang: Rang) -> CurrentUser {
        CurrentUser {
            id: pk(id),
            username: name.into(),
            ..user(rang, false)
        }
    }

    #[tokio::test]
    async fn the_constraint_carries_the_admitted_account() {
        let router = || Router::new().route("/who", get(who));
        for (label, account, id, name) in [
            ("admin", named("alice", 2, Rang::Admin), 2, "alice"),
            ("dirigeant", named("bob", 3, Rang::Dirigeant), 3, "bob"),
            ("superuser", named("carol", 4, Rang::Superuser), 4, "carol"),
            (
                "staff group member",
                CurrentUser {
                    id: pk(5),
                    username: "dave".into(),
                    ..user(Rang::Lambda, true)
                },
                5,
                "dave",
            ),
        ] {
            let (status, _, body) = call(router(), Some(account), "/admin", "/who").await;
            assert_eq!(status, StatusCode::OK, "{label}");
            assert_eq!(body, format!("{}:{name}", pk(id)), "{label}");
        }
    }

    #[tokio::test]
    async fn the_constraint_never_carries_a_refused_account() {
        let router = Router::new().route("/who", get(who));
        let (status, _, body) = call(
            router,
            Some(named("eve", 6, Rang::Lambda)),
            "/admin",
            "/who",
        )
        .await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert!(
            !body.contains("eve") && !body.contains("mismatch"),
            "{body}"
        );
    }

    fn panel() -> Router {
        Router::new().route("/panel", get(seen))
    }

    #[tokio::test]
    async fn every_account_with_admin_access_reaches_the_handler_constrained() {
        for (label, account) in [
            ("admin", user(Rang::Admin, false)),
            ("dirigeant", user(Rang::Dirigeant, false)),
            ("superuser", user(Rang::Superuser, false)),
            ("staff group member", user(Rang::Lambda, true)),
        ] {
            let (status, location, body) = call(panel(), Some(account), "/admin", "/panel").await;
            assert_eq!(status, StatusCode::OK, "{label}");
            assert_eq!(location, None, "{label}");
            assert_eq!(body, "constrained", "{label}");
        }
    }

    #[tokio::test]
    async fn without_admin_access_the_login_is_shown_and_the_handler_not_reached() {
        for (label, account) in [
            ("anonymous", None),
            ("lambda without group", Some(user(Rang::Lambda, false))),
        ] {
            let (status, location, body) = call(panel(), account, "/admin", "/panel").await;
            assert_eq!(status, StatusCode::SEE_OTHER, "{label}");
            assert_eq!(location.as_deref(), Some("/admin/login"), "{label}");
            assert!(
                !body.contains("constrained") && !body.contains("free"),
                "{label}"
            );
        }
    }

    #[tokio::test]
    async fn the_login_redirect_follows_the_mount_prefix_without_double_slash() {
        let (_, location, _) = call(panel(), None, "/mnt/secret-admin/", "/panel").await;
        assert_eq!(location.as_deref(), Some("/mnt/secret-admin/login"));
    }

    /// No matched route: the request goes on untouched, the constraint is
    /// not given to something the panel doesn't serve.
    #[tokio::test]
    async fn an_unmatched_path_gets_no_constraint() {
        let router = Router::new().fallback(seen);
        let (status, _, body) =
            call(router, Some(user(Rang::Admin, false)), "/admin", "/nowhere").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, "free");
    }
}

#[cfg(all(test, feature = "sqlite"))]
mod declared_route_constraint_tests {
    use std::sync::Arc;

    use axum::{
        Extension, Router,
        body::Body,
        extract::Request,
        http::StatusCode,
        middleware::{self, Next},
        routing::get,
    };
    use sea_orm::{ActiveModelTrait, ActiveValue::Set, ConnectionTrait, Schema};
    use tower::ServiceExt;
    use tower_sessions::{MemoryStore, Session};

    use super::{declared_route_access, fresh_user};
    use crate::{
        admin::router::routes::AdminState,
        auth::{
            constants::SESSION_USER_ID_KEY,
            current_user::CurrentUser,
            gate::{AdminConstraint, test_support::fixtures::pk},
            permissions::rank::Rang,
            user,
        },
        config::RuniqueConfig,
        engine::RuniqueEngine,
        middleware::session::{AccountRead, auth_middleware},
        schema::Pk,
        utils::aliases::AEngine,
    };

    /// Two admins, to tell the right one, and a plain member.
    async fn engine() -> AEngine {
        let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
        conn.execute(
            &Schema::new(sea_orm::DatabaseBackend::Sqlite).create_table_from_entity(user::Entity),
        )
        .await
        .unwrap();
        let now = chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        for (id, name, active, admin) in [
            (pk(1), "alice", true, true),
            (pk(2), "bob", true, true),
            (pk(3), "member", true, false),
        ] {
            user::ActiveModel {
                id: Set(id),
                username: Set(name.into()),
                email: Set(format!("{name}@example.com")),
                password: Set("x".into()),
                is_active: Set(active),
                is_dirigeant: Set(false),
                is_admin: Set(admin),
                is_superuser: Set(false),
                activated_at: Set(Some(now)),
                ..Default::default()
            }
            .insert(&conn)
            .await
            .unwrap();
        }
        Arc::new(RuniqueEngine::new(
            RuniqueConfig::default(),
            tera::Tera::default(),
            conn,
        ))
    }

    /// The constraint's account and the extension's, from the handler.
    async fn who(req: Request) -> String {
        let carried = req.extensions().get::<AdminConstraint>().map(|c| &c.0);
        let ext = req.extensions().get::<CurrentUser>();
        match (carried, ext) {
            (Some(c), Some(e)) if c.id == e.id && c.username == e.username => {
                format!("{}:{}", c.id, c.username)
            }
            (None, None) => "none".to_string(),
            _ => "mismatch".to_string(),
        }
    }

    fn account(id: Pk, username: &str) -> CurrentUser {
        CurrentUser {
            id,
            username: username.into(),
            rang: Rang::Admin,
            groupes: Vec::new(),
            droits: Vec::new(),
        }
    }

    /// The auth middleware's reading serves the admin too: no second lookup.
    /// An account that isn't the session's is never taken.
    #[tokio::test]
    async fn the_account_already_read_for_the_request_is_not_read_again() {
        let engine = engine().await;
        let session = Session::new(None, Arc::new(MemoryStore::default()), None);
        let name = |user: Option<CurrentUser>| user.map(|u| u.username);

        let read = AccountRead(account(pk(9), "not in the table"));
        let user = fresh_user(&engine, &session, pk(9), Some(read)).await;
        assert_eq!(name(user.unwrap()).as_deref(), Some("not in the table"));

        let read = AccountRead(account(pk(9), "someone else"));
        let user = fresh_user(&engine, &session, pk(1), Some(read)).await;
        assert_eq!(name(user.unwrap()).as_deref(), Some("alice"));

        let user = fresh_user(&engine, &session, pk(9), None).await;
        assert_eq!(name(user.unwrap()), None);
    }

    #[tokio::test]
    async fn the_auth_middleware_hands_over_the_account_it_read() {
        let engine = engine().await;
        let session = Session::new(None, Arc::new(MemoryStore::default()), None);
        session.insert(SESSION_USER_ID_KEY, pk(2)).await.unwrap();
        let read = |req: Request| async move {
            let read = req.extensions().get::<AccountRead>();
            read.map_or("none".to_string(), |read| read.0.username.clone())
        };
        let app = Router::new()
            .route("/page", get(read))
            .layer(middleware::from_fn(auth_middleware));
        let mut req = Request::builder().uri("/page").body(Body::empty()).unwrap();
        req.extensions_mut().insert(engine);
        req.extensions_mut().insert(session);
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(crate::utils::response_text(resp).await, "bob");
    }

    async fn call(engine: AEngine, signed_in: Option<Pk>) -> (StatusCode, String) {
        let session = Session::new(None, Arc::new(MemoryStore::default()), None);
        if let Some(id) = signed_in {
            session.insert(SESSION_USER_ID_KEY, id).await.unwrap();
        }
        let config = crate::admin::config::AdminConfig::new();
        let state = Extension(Arc::new(AdminState {
            paths: crate::admin::router::AdminPaths::new(&config.prefix),
            sheets: Default::default(),
            config: Arc::new(config),
            login_guard: None,
        }));
        let app = Router::new()
            .route("/page", get(who))
            .layer(middleware::from_fn(declared_route_access))
            .layer(state)
            .layer(middleware::from_fn(move |mut req: Request, next: Next| {
                let engine = engine.clone();
                let session = session.clone();
                async move {
                    req.extensions_mut().insert(engine);
                    req.extensions_mut().insert(session);
                    next.run(req).await
                }
            }));
        let resp = app
            .oneshot(Request::builder().uri("/page").body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = resp.status();
        (status, crate::utils::response_text(resp).await)
    }

    #[tokio::test]
    async fn the_constraint_carries_the_account_read_from_the_session() {
        let engine = engine().await;
        let (status, body) = call(engine.clone(), Some(pk(1))).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, format!("{}:alice", pk(1)));
        let (status, body) = call(engine, Some(pk(2))).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, format!("{}:bob", pk(2)));
    }

    #[tokio::test]
    async fn a_refused_account_gets_no_constraint_and_no_handler() {
        let engine = engine().await;
        for (label, signed_in) in [
            ("member", Some(pk(3))),
            ("unknown id", Some(pk(9))),
            ("anonymous", None),
        ] {
            let (status, body) = call(engine.clone(), signed_in).await;
            assert_eq!(status, StatusCode::SEE_OTHER, "{label}");
            assert_eq!(body, "", "{label}");
        }
    }

    /// The database not answering says nothing about the account: neither the
    /// handler nor a redirect, and the session is left alone.
    #[tokio::test]
    async fn an_account_that_cannot_be_read_gets_a_503_and_no_handler() {
        let engine = engine().await;
        let (status, _) = call(engine.clone(), Some(pk(1))).await;
        assert_eq!(status, StatusCode::OK, "readable: served");

        engine
            .db
            .execute_unprepared("DROP TABLE eihwaz_users")
            .await
            .unwrap();
        let (status, body) = call(engine, Some(pk(1))).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body, "");
    }

    /// Checked here too: a session the auth middleware couldn't close still
    /// holds its `user_id`, and must not reach an admin route.
    #[tokio::test]
    async fn an_outdated_session_gets_no_constraint_and_no_handler() {
        let engine = engine().await;
        crate::auth::BuiltinUserEntity::increase_session_version(&engine.db, pk(1))
            .await
            .unwrap();

        let (status, body) = call(engine.clone(), Some(pk(1))).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(body, "");

        let (status, body) = call(engine, Some(pk(2))).await;
        assert_eq!(status, StatusCode::OK, "another account is left alone");
        assert_eq!(body, format!("{}:bob", pk(2)));
    }
}
