//! `LoginGuard` face à une rafale : les essais envoyés en même temps ne doivent
//! pas dépasser `max_attempts`.
//!
//! `cargo test --features sqlite,admin --test mod login_guard_race`

use crate::helpers::{
    db,
    framework_tables::{
        GROUPES_DDL, GROUPES_DROITS_DDL, HISTORY_DDL, RESET_TOKENS_DDL, SESSIONS_DDL, USERS_DDL,
        USERS_GROUPES_DDL,
    },
};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use runique::{app::RuniqueApp, auth::LoginGuard, config::RuniqueConfig};
use tokio::task::JoinSet;
use tower::ServiceExt;

const LOGIN: &str = "/secret-admin/login";
const MAX: u32 = 5;
/// Compte inexistant : chaque essai est un échec, et la vérification du hash
/// (factice) a lieu quand même.
const NAME: &str = "ghost";

#[cfg(feature = "admin")]
async fn app(guard: LoginGuard) -> Router {
    let dbc = db::fresh_db().await;
    for ddl in [
        USERS_DDL,
        GROUPES_DDL,
        GROUPES_DROITS_DDL,
        USERS_GROUPES_DDL,
        HISTORY_DDL,
        RESET_TOKENS_DDL,
        SESSIONS_DDL,
    ] {
        db::exec(&dbc, ddl).await;
    }
    let mut config = RuniqueConfig::from_env();
    config.dev = true;
    config.debug = false;
    config.server.security.secret_key = "a-long-enough-test-secret-key-0123456789-abcdef".into();
    RuniqueApp::builder(config)
        .with_database(dbc)
        .routes(Router::new())
        .with_admin(move |a| a.path("/secret-admin").with_login_guard(guard))
        .build()
        .await
        .expect("app")
        .router
}

/// Cookie de session et token CSRF d'un visiteur de la page de connexion.
async fn visit(app: &Router) -> (String, String) {
    let req = Request::builder().uri(LOGIN).body(Body::empty()).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let header_of = |name: &str| {
        resp.headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_else(|| panic!("en-tête {name} absent"))
            .to_string()
    };
    let cookie = header_of(header::SET_COOKIE.as_str());
    let cookie = cookie.split(';').next().unwrap().to_string();
    (cookie, header_of("x-csrf-token"))
}

fn wrong_password(cookie: &str, token: &str) -> Request<Body> {
    // Le token masqué est en base64 URL-safe : rien à encoder.
    let body = format!("csrf_token={token}&username={NAME}&password=wrong-password");
    Request::builder()
        .method("POST")
        .uri(LOGIN)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(header::COOKIE, cookie)
        .body(Body::from(body))
        .unwrap()
}

/// Témoin : un par un, la limite tient. S'il échoue, le test lui-même est à
/// revoir (CSRF, route), pas le guard.
#[cfg(feature = "admin")]
#[tokio::test]
async fn sequential_attempts_stop_at_the_limit() {
    let guard = LoginGuard::new().max_attempts(MAX).lockout_secs(300);
    let app = app(guard.clone()).await;
    let (cookie, token) = visit(&app).await;

    for _ in 0..MAX + 3 {
        let resp = app
            .clone()
            .oneshot(wrong_password(&cookie, &token))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    assert_eq!(guard.attempts(NAME), MAX);
}

/// En rafale : `attempts` compte les mots de passe réellement vérifiés.
#[cfg(feature = "admin")]
#[tokio::test]
async fn parallel_attempts_stop_at_the_limit() {
    let guard = LoginGuard::new().max_attempts(MAX).lockout_secs(300);
    let app = app(guard.clone()).await;
    let (cookie, token) = visit(&app).await;

    let mut burst = JoinSet::new();
    for _ in 0..50 {
        burst.spawn(app.clone().oneshot(wrong_password(&cookie, &token)));
    }
    while let Some(done) = burst.join_next().await {
        assert_eq!(done.expect("task").unwrap().status(), StatusCode::OK);
    }

    let checked = guard.attempts(NAME);
    assert!(checked > 0, "aucun essai n'a atteint la vérification");
    assert!(
        checked <= MAX,
        "{checked} mots de passe vérifiés pour une limite de {MAX}"
    );
}
