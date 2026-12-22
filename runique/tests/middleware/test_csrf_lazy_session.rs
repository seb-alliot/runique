//! A session is opened only when there is something to put in it.
//!
//! One test per case: a visitor without a cookie on a page without a form
//! (nothing opened), on a page handing its token out (session and token), a
//! visitor coming back with its cookie (same session, token kept), a cookie
//! whose session is gone (a new visitor again), a logged-in user (unchanged),
//! and a write refused to a visitor without a session (nothing opened).

use axum::{
    Extension, Router,
    body::Body,
    http::{Request, Response},
    middleware,
    routing::{get, post},
};
use runique::{
    auth::session::login, middleware::security::csrf::csrf_middleware, security::csrf::CsrfToken,
};
use tower::ServiceExt;
use tower_sessions::{MemoryStore, Session, SessionManagerLayer};

use crate::helpers::{assert::assert_status, pk::pk, server::build_engine, user::test_user};

async fn log_in(session: Session) -> &'static str {
    login(&session, &test_user(pk(1), "setsuna", false), None, false)
        .await
        .expect("login");
    "logged in"
}

/// A page handing the visitor its token, as one with a form does.
async fn page_with_form(Extension(token): Extension<CsrfToken>) -> &'static str {
    let _ = token.masked();
    "form"
}

/// Its own session store: two apps never know each other's sessions.
async fn app() -> Router {
    Router::new()
        .route("/form", get(page_with_form))
        .route("/plain", get(|| async { "plain" }))
        .route("/login", post(log_in))
        .route("/submit", post(|| async { "submitted" }))
        .layer(middleware::from_fn_with_state(
            build_engine().await,
            csrf_middleware,
        ))
        .layer(SessionManagerLayer::new(MemoryStore::default()))
}

fn get_page(uri: &str, cookie: Option<&str>) -> Request<Body> {
    let mut request = Request::get(uri);
    if let Some(cookie) = cookie {
        request = request.header("cookie", cookie);
    }
    request.body(Body::empty()).expect("request")
}

fn post_to(uri: &str, cookie: Option<&str>, masked_token: Option<&str>) -> Request<Body> {
    let mut request = Request::post(uri);
    if let Some(cookie) = cookie {
        request = request.header("cookie", cookie);
    }
    if let Some(token) = masked_token {
        request = request.header("X-CSRF-Token", token);
    }
    request.body(Body::empty()).expect("request")
}

async fn send(app: &Router, request: Request<Body>) -> Response<Body> {
    app.clone().oneshot(request).await.expect("response")
}

fn header(resp: &Response<Body>, name: &str) -> Option<String> {
    resp.headers()
        .get(name)
        .map(|value| value.to_str().expect("ASCII header").to_string())
}

/// The `name=value` part of the session cookie the response sets.
fn session_cookie(resp: &Response<Body>) -> String {
    let set = header(resp, "set-cookie").expect("the response should set the session cookie");
    set.split(';').next().unwrap_or(&set).to_string()
}

fn masked_token(resp: &Response<Body>) -> String {
    header(resp, "x-csrf-token").expect("the response should carry a CSRF token")
}

fn raw(masked: &str) -> String {
    CsrfToken::unmasked(masked)
        .expect("a well-formed masked token")
        .as_str()
        .to_string()
}

/// The response leaves the browser without a session: no cookie set, or the
/// one it sent taken back.
fn assert_no_session_opened(resp: &Response<Body>) {
    if let Some(set) = header(resp, "set-cookie") {
        assert!(
            set.contains("Max-Age=0"),
            "no session should be opened, got the cookie `{set}`"
        );
    }
    assert!(
        header(resp, "x-csrf-token").is_none(),
        "no token should be handed out without a session"
    );
}

// ── No cookie, page without a form ──────────────────────────────────────────

#[tokio::test]
async fn a_visitor_without_a_cookie_on_a_page_without_a_form_gets_no_session() {
    let app = app().await;

    let resp = send(&app, get_page("/plain", None)).await;

    assert_status(&resp, 200);
    assert!(
        header(&resp, "set-cookie").is_none(),
        "a page without a form must not set the session cookie"
    );
    assert!(
        header(&resp, "x-csrf-token").is_none(),
        "no token to hand out: nothing was written anywhere"
    );
}

// ── No cookie, page with a form ─────────────────────────────────────────────

#[tokio::test]
async fn a_visitor_without_a_cookie_on_a_page_with_a_form_gets_a_session_and_its_token() {
    let app = app().await;

    let resp = send(&app, get_page("/form", None)).await;
    assert_status(&resp, 200);
    let cookie = session_cookie(&resp);
    let token = masked_token(&resp);

    // The token handed out is the one the session holds: it is accepted.
    let write = send(&app, post_to("/submit", Some(&cookie), Some(&token))).await;
    assert_status(&write, 200);
}

// ── Cookie and its session ──────────────────────────────────────────────────

#[tokio::test]
async fn a_visitor_coming_back_with_its_cookie_keeps_its_session_and_its_token() {
    let app = app().await;
    let first = send(&app, get_page("/form", None)).await;
    let cookie = session_cookie(&first);
    let token = masked_token(&first);

    // A page without a form: the session is used as it is, token included.
    let plain = send(&app, get_page("/plain", Some(&cookie))).await;
    assert_status(&plain, 200);
    assert!(
        header(&plain, "set-cookie").is_none(),
        "the session exists: no other cookie"
    );
    assert_eq!(raw(&masked_token(&plain)), raw(&token), "the token is kept");

    // Another page with a form: the same token again, never a new one.
    let again = send(&app, get_page("/form", Some(&cookie))).await;
    assert!(header(&again, "set-cookie").is_none());
    assert_eq!(raw(&masked_token(&again)), raw(&token));

    // And the first token still works.
    let write = send(&app, post_to("/submit", Some(&cookie), Some(&token))).await;
    assert_status(&write, 200);
}

// ── Cookie whose session is gone ────────────────────────────────────────────

#[tokio::test]
async fn a_cookie_whose_session_is_gone_is_a_new_visitor() {
    // The cookie of another store: this app never knew that session, as when
    // it has expired.
    let elsewhere = app().await;
    let gone = send(&elsewhere, get_page("/form", None)).await;
    let gone_cookie = session_cookie(&gone);
    let gone_token = masked_token(&gone);

    let app = app().await;

    // On a page without a form: no session, as for a visitor without a cookie.
    let plain = send(&app, get_page("/plain", Some(&gone_cookie))).await;
    assert_status(&plain, 200);
    assert_no_session_opened(&plain);

    // On a page with a form: a new session, with its own token.
    let form = send(&app, get_page("/form", Some(&gone_cookie))).await;
    let cookie = session_cookie(&form);
    let token = masked_token(&form);
    assert_ne!(
        cookie, gone_cookie,
        "a new session, not the one that is gone"
    );
    assert_ne!(raw(&token), raw(&gone_token));

    // The token of the session that is gone is refused, the new one accepted.
    let old = send(&app, post_to("/submit", Some(&cookie), Some(&gone_token))).await;
    assert_status(&old, 403);
    let new = send(&app, post_to("/submit", Some(&cookie), Some(&token))).await;
    assert_status(&new, 200);
}

// ── Logged-in user ──────────────────────────────────────────────────────────

#[tokio::test]
async fn a_logged_in_user_keeps_its_session_and_its_token_on_every_page() {
    let app = app().await;
    let visit = send(&app, get_page("/form", None)).await;
    let logged_in = send(
        &app,
        post_to(
            "/login",
            Some(&session_cookie(&visit)),
            Some(&masked_token(&visit)),
        ),
    )
    .await;
    assert_status(&logged_in, 200);
    let cookie = session_cookie(&logged_in);
    let token = masked_token(&logged_in);

    // With or without a form, the answer carries the session's token.
    for uri in ["/plain", "/form"] {
        let page = send(&app, get_page(uri, Some(&cookie))).await;
        assert_status(&page, 200);
        assert_eq!(raw(&masked_token(&page)), raw(&token), "{uri}");
    }

    let write = send(&app, post_to("/submit", Some(&cookie), Some(&token))).await;
    assert_status(&write, 200);
}

// ── A write without a session ───────────────────────────────────────────────

#[tokio::test]
async fn a_write_without_a_session_is_refused_and_opens_none() {
    let app = app().await;

    // No cookie, no token.
    let bare = send(&app, post_to("/submit", None, None)).await;
    assert_status(&bare, 403);
    assert_no_session_opened(&bare);

    // No cookie, the token of a session of another store: no session here
    // holds it.
    let elsewhere = self::app().await;
    let other = send(&elsewhere, get_page("/form", None)).await;
    let forged = send(&app, post_to("/submit", None, Some(&masked_token(&other)))).await;
    assert_status(&forged, 403);
    assert_no_session_opened(&forged);

    // A page without a form after these refusals: still nothing opened.
    let plain = send(&app, get_page("/plain", None)).await;
    assert!(header(&plain, "set-cookie").is_none());
}
