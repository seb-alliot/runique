//! `GET/POST {admin}/login` and the logout.
use std::sync::Arc;

use axum::{
    Extension,
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use serde::Deserialize;

use super::routes::AdminState;
use crate::{
    admin::{
        router::context::{LoginContext, LoginForm, insert_page_fields},
        template::Page,
        translation::insert_admin_messages,
    },
    aliases::{AppResult, StrMap},
    auth::{
        authenticate_admin,
        login_guard::LoginGuard,
        session::{login, logout},
        user::current_user::CurrentUser,
    },
    flash_now,
    http::request::Request,
    security::{
        csrf::{CSRF_TOKEN_KEY, log_refusal, verify_token},
        hosts::trusted_proxies::ClientIp,
    },
    translation::{current_lang, t, tf},
};

#[derive(Deserialize)]
struct AdminLogin {
    username: String,
    password: String,
    #[serde(default)]
    csrf_token: String,
}

/// `load_admin_user` (outer layer) puts the account here only while the
/// database still lets it into the admin: the session alone vouches for nothing.
fn signed_in_admin(current_user: Option<&Extension<CurrentUser>>) -> bool {
    current_user.is_some_and(|Extension(user)| user.can_access_admin())
}

pub(super) async fn admin_login_get(
    Extension(admin): Extension<Arc<AdminState>>,
    Query(params): Query<StrMap>,
    current_user: Option<Extension<CurrentUser>>,
    req: Request,
) -> AppResult<Response> {
    let from_logout = params.get("from").is_some_and(|v| v == "logout");
    if !from_logout && signed_in_admin(current_user.as_ref()) {
        return Ok(Redirect::to(&admin.paths.dashboard).into_response());
    }

    render_login(req, &admin, None)
}

/// The sign-in page, saying why the last one failed, if it did.
fn render_login(
    mut req: Request,
    admin: &AdminState,
    error: Option<String>,
) -> AppResult<Response> {
    insert_admin_messages(&mut req.context, "login");
    req.context
        .insert("stylesheets", admin.sheets.of(Page::Login, ""));
    insert_page_fields(
        &mut req,
        &LoginContext {
            admin_prefix: admin.config.prefix.trim_end_matches('/').to_string(),
            site_title: super::site_title(&admin.config),
            lang: current_lang().code(),
            login: LoginForm {
                action: admin.paths.login.clone(),
                site_url: admin.config.view_site_href().to_string(),
                error,
            },
        },
    )?;
    req.render(Page::Login.template())
}

/// The same after a sign-in that failed.
fn login_failed(req: Request, admin: &AdminState, error: String) -> Response {
    render_login(req, admin, Some(error)).unwrap_or_else(IntoResponse::into_response)
}

pub(super) async fn admin_login_post(
    Extension(admin): Extension<Arc<AdminState>>,
    current_user: Option<Extension<CurrentUser>>,
    client_ip: Option<Extension<ClientIp>>,
    req: Request,
) -> Response {
    // Keys the guard's anonymous attempts (empty username) per client, not in one bucket.
    let ip = client_ip.map_or_else(|| "unknown".to_string(), |Extension(c)| c.0.to_string());
    if signed_in_admin(current_user.as_ref()) {
        return Redirect::to(&admin.paths.dashboard).into_response();
    }
    // Fail fast under memory pressure: a saturated session store would refuse the new
    // session at commit time and surface as a generic 500. Return a clean 503 instead.
    if req.engine.session_store_saturated() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    let data = AdminLogin {
        username: req.prisme.data.get("username").cloned().unwrap_or_default(),
        password: req.prisme.data.get("password").cloned().unwrap_or_default(),
        csrf_token: req
            .prisme
            .data
            .get(CSRF_TOKEN_KEY)
            .cloned()
            .unwrap_or_default(),
    };
    let csrf_valid = verify_token(&data.csrf_token, req.csrf_token.as_str());
    if !csrf_valid {
        log_refusal(
            &admin.paths.login,
            if data.csrf_token.is_empty() {
                runique_i18n::keys::framework::csrf::log::REASON_ADMIN_LOGIN_MISSING
            } else {
                runique_i18n::keys::framework::csrf::log::REASON_ADMIN_LOGIN_MISMATCH
            },
        );
        let error = t(runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING);
        return login_failed(req, &admin, error.into_owned());
    }

    // Login guard verification (brute-force)
    if let Some(guard) = &admin.login_guard {
        let key = LoginGuard::effective_key(&data.username, &ip);
        if !guard.try_acquire(&key) {
            let secs = guard.remaining_lockout_secs(&key).unwrap_or(0);
            let error = tf(runique_i18n::keys::admin::login::error::LOCKED, &[secs]);
            return login_failed(req, &admin, error);
        }
    }

    let result = authenticate_admin(&req.engine.db, &data.username, &data.password).await;

    if let Some(user) = result {
        if let Some(guard) = &admin.login_guard {
            let key = LoginGuard::effective_key(&data.username, &ip);
            guard.record_success(&key);
        }

        let db_store = req.engine.sessions.database.clone();
        let exclusive = req.engine.config.server.session.one_device_at_a_time;
        if login(&req.session, &user, db_store.as_deref(), exclusive)
            .await
            .is_err()
        {
            let error = t(runique_i18n::keys::admin::login::error::SESSION);
            return login_failed(req, &admin, error.into_owned());
        }

        Redirect::to(&admin.paths.dashboard).into_response()
    } else {
        let error = t(runique_i18n::keys::admin::login::error::CREDENTIALS);
        login_failed(req, &admin, error.into_owned())
    }
}

pub(super) async fn admin_logout(
    Extension(admin): Extension<Arc<AdminState>>,
    req: Request,
) -> AppResult<Response> {
    // A form sent from another site without the token (an older browser sends
    // no `Sec-Fetch-Site`) must not sign the user out.
    if !req.prisme.csrf_valid {
        log_refusal(
            &admin.paths.logout,
            runique_i18n::keys::framework::csrf::log::REASON_ADMIN_LOGOUT,
        );
        return Ok(Redirect::to(&admin.paths.dashboard).into_response());
    }
    let session = &req.session;
    let db_store = req.engine.sessions.database.clone();
    // A failed revocation is an error page, not a "logged out" notice: the
    // session is still alive and the user must know to try again.
    logout(session, db_store.as_deref()).await?;
    let login_url = format!("{}?from=logout", admin.paths.login);
    flash_now!(info => t(runique_i18n::keys::admin::logout::info::SUCCESS).as_ref());
    Ok(Redirect::to(&login_url).into_response())
}
