//! The steps of `build()` and `run()` seen on the application they produce:
//! the welcome page next to a reset page on `/`, the reset page of the admin,
//! the features the engine keeps (the log writers are in `log_guards_app.rs`), the limit of
//! custom middlewares, the server that really listens. Written from
//! cargo-mutants survivors (2026-12-04).
use std::{net::SocketAddr, time::Duration};

use axum::{Router, routing::get};
use runique::{
    app::RuniqueApp,
    config::RuniqueConfig,
    log::{LogOutput, LogRotation},
};
use sea_orm::Database;
use serial_test::serial;

use crate::helpers::db::fresh_db;

const WELCOME: &str = "Runique is running";

/// A development configuration, listening nowhere in particular.
fn dev_config() -> RuniqueConfig {
    let mut config = RuniqueConfig::from_env();
    config.dev = true;
    config.security.acme_enabled = false;
    config.server.secret_key = "a-long-enough-test-secret-key-for-production-0123456789".into();
    config
}

/// Serves a built router on a free port, the way `run()` does (with the
/// client's address), and returns its base URL.
async fn serve(router: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            listener,
            router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap()
    });
    format!("http://{addr}")
}

async fn get_page(base: &str, path: &str) -> (u16, String) {
    let resp = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap()
        .get(format!("{base}{path}"))
        .send()
        .await
        .unwrap();
    (resp.status().as_u16(), resp.text().await.unwrap())
}

// ── welcome_page: the reset form on `/` takes the place of the welcome page ──

/// A development app declaring no route at all, with the "forgot password"
/// form at `forgot_route`.
async fn dev_app_with_reset_at(forgot_route: &str) -> String {
    let app = RuniqueApp::builder(dev_config())
        .with_database(fresh_db().await)
        .with_password_reset(|pr| pr.forgot_route(forgot_route))
        .static_files(|s| s.enabled(false))
        .build()
        .await
        .expect("app builds");
    serve(app.router).await
}

#[tokio::test]
#[serial]
async fn a_reset_form_on_root_is_served_instead_of_the_welcome_page() {
    let base = dev_app_with_reset_at("/").await;
    let (status, body) = get_page(&base, "/").await;
    assert_eq!(status, 200);
    assert!(body.contains("<form"), "{body}");
    assert!(!body.contains(WELCOME), "{body}");
    assert_eq!(get_page(&base, "/forgot-password").await.0, 404);
}

#[tokio::test]
#[serial]
async fn a_reset_form_elsewhere_leaves_root_to_the_welcome_page() {
    let base = dev_app_with_reset_at("/forgot-password").await;
    let (status, body) = get_page(&base, "/").await;
    assert_eq!(status, 200);
    assert!(body.contains(WELCOME), "{body}");
    let (status, body) = get_page(&base, "/forgot-password").await;
    assert_eq!(status, 200);
    assert!(body.contains("<form"), "{body}");
    assert!(!body.contains(WELCOME), "{body}");
}

// ── admin_reset_page: the reset page exists for an enabled admin only ───────

#[cfg(feature = "admin")]
async fn app_with_admin(admin: bool) -> String {
    let builder = RuniqueApp::builder(dev_config())
        .with_database(fresh_db().await)
        .routes(Router::new().route("/", get(|| async { "home" })))
        .static_files(|s| s.enabled(false));
    let router = if admin {
        builder
            .with_admin(|a| a.path("/admin"))
            .build()
            .await
            .expect("app builds")
            .router
    } else {
        builder.build().await.expect("app builds").router
    };
    serve(router).await
}

#[cfg(feature = "admin")]
#[tokio::test]
#[serial]
async fn an_enabled_admin_serves_the_page_its_reset_links_lead_to() {
    let base = app_with_admin(true).await;
    // An unknown token is answered by the reset page, not by a missing route.
    assert_ne!(
        get_page(&base, "/reset-password/unknown-token").await.0,
        404
    );
    // The form to ask for a link stays closed: the site declared none.
    assert_eq!(get_page(&base, "/forgot-password").await.0, 404);
}

#[cfg(feature = "admin")]
#[tokio::test]
#[serial]
async fn without_an_admin_nor_a_declared_reset_there_is_no_reset_page() {
    let base = app_with_admin(false).await;
    assert_eq!(
        get_page(&base, "/reset-password/unknown-token").await.0,
        404
    );
    assert_eq!(get_page(&base, "/forgot-password").await.0, 404);
}

// ── start_logging: the writers of the log files live as long as the app ─────

#[tokio::test]
#[serial]
async fn an_application_owning_the_subscriber_gets_no_writer() {
    let dir = std::env::temp_dir().join(format!("runique_external_{}", std::process::id()));
    let app = RuniqueApp::builder(dev_config())
        .with_database(fresh_db().await)
        .with_log(|l| {
            l.output(LogOutput::file(dir.join("app.log")).rotation(LogRotation::Never))
                .external()
        })
        .static_files(|s| s.enabled(false))
        .build()
        .await
        .expect("app builds");
    assert!(app._log_guards.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

// ── middleware_features: the engine keeps what was staged ───────────────────

#[tokio::test]
#[serial]
async fn the_engine_keeps_the_staged_features() {
    let app = RuniqueApp::builder(dev_config())
        .with_database(fresh_db().await)
        .static_files(|s| s.enabled(false))
        .middleware(|m| m.with_exclusive_login(true))
        .build()
        .await
        .expect("app builds");
    let features = &app.engine.features;
    assert!(features.exclusive_login);
    // A development app has no host validation and no HTTP cache: not the
    // `MiddlewareConfig::default()` that turns both on.
    assert!(!features.enable_host_validation);
    assert!(!features.enable_cache);
    assert!(features.enable_debug_errors);

    let app = RuniqueApp::builder(dev_config())
        .with_database(fresh_db().await)
        .static_files(|s| s.enabled(false))
        .build()
        .await
        .expect("app builds");
    assert!(!app.engine.features.exclusive_login, "off unless asked");
}

#[tokio::test]
#[serial]
async fn allowed_hosts_reach_the_engine_features() {
    let app = RuniqueApp::builder(dev_config())
        .with_database(fresh_db().await)
        .static_files(|s| s.enabled(false))
        .middleware(|m| m.with_allowed_hosts(|h| h.enabled(true).host("good.example")))
        .build()
        .await
        .expect("app builds");
    assert!(app.engine.features.enable_host_validation);
}

// ── check_slots: the custom middlewares stop where the fixed slots begin ────

async fn built_with_customs(count: usize) -> Result<RuniqueApp, String> {
    RuniqueApp::builder(dev_config())
        .with_database(fresh_db().await)
        .static_files(|s| s.enabled(false))
        .middleware(|m| (0..count).fold(m, |m, _| m.add_custom(|router| router)))
        .build()
        .await
        .map_err(|e| e.to_string())
}

#[tokio::test]
#[serial]
async fn ten_custom_middlewares_fit_before_the_open_redirect_slot() {
    assert!(built_with_customs(10).await.is_ok());
}

#[tokio::test]
#[serial]
async fn the_eleventh_custom_middleware_is_refused_instead_of_sharing_a_slot() {
    let refusal = built_with_customs(11).await.err().expect("refused");
    assert!(refusal.contains("OpenRedirect"), "{refusal}");
    assert!(refusal.contains("Custom"), "{refusal}");
    assert!(refusal.contains("70"), "{refusal}");
}

// ── run: the server really listens, and says when it cannot ─────────────────

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

async fn app_on(port: u16) -> RuniqueApp {
    let mut config = dev_config();
    config.server.ip_server = "127.0.0.1".into();
    config.server.port = port;
    RuniqueApp::builder(config)
        .with_database(Database::connect("sqlite::memory:").await.unwrap())
        .routes(Router::new().route("/", get(|| async { "served by run" })))
        .static_files(|s| s.enabled(false))
        .build()
        .await
        .expect("app builds")
}

#[tokio::test]
#[serial]
async fn run_serves_the_app_on_its_address() {
    let port = free_port();
    let app = app_on(port).await;
    // The server is up when it answers: tried again until it does.
    let probe = async {
        for _ in 0..200 {
            if let Ok(resp) = reqwest::get(format!("http://127.0.0.1:{port}/")).await {
                return Some((resp.status().as_u16(), resp.text().await.unwrap()));
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        None
    };
    tokio::select! {
        outcome = app.run() => panic!("the server stopped by itself: {outcome:?}"),
        seen = probe => assert_eq!(seen, Some((200, "served by run".to_string()))),
    }
}

#[tokio::test]
#[serial]
async fn run_fails_when_its_address_is_taken() {
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let app = app_on(port).await;
    let outcome = tokio::time::timeout(Duration::from_secs(10), app.run())
        .await
        .expect("run returns at once when it cannot bind");
    let error = outcome.expect_err("the address is taken").to_string();
    assert!(!error.is_empty());
    drop(taken);
}
