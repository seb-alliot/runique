use std::sync::Arc;

use axum::Router;
use serial_test::serial;
use tracing::Level;
use tracing_test::traced_test;

use super::MiddlewareStaging;
use crate::{
    config::RuniqueConfig,
    engine::RuniqueEngine,
    log::{RuniqueLog, log_init, reset_log_for_test},
};

/// Applies the stack of a development app with the given settings, the
/// slots traced: whether `HttpsRedirect` stands in the stack is read there.
async fn stack(enforce_https: bool, acme_enabled: bool) {
    let mut config = RuniqueConfig {
        dev: true,
        ..RuniqueConfig::default()
    };
    config.server.tls.redirect_to_https = enforce_https;
    config.server.tls.certificate.automatic = acme_enabled;
    let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let mut engine = RuniqueEngine::new(config, tera::Tera::default(), db);
    let staging = MiddlewareStaging::new(engine.config.server.clone());
    engine.sessions = staging.session_stores(&engine.config.server.session, None);
    reset_log_for_test();
    log_init(RuniqueLog::new().builder(|b| b.middleware(Level::INFO)));
    let applied = staging.apply_middleware(Router::new(), Arc::new(engine));
    reset_log_for_test();
    let _ = applied.unwrap();
}

#[tokio::test]
#[serial]
#[traced_test]
async fn the_redirect_is_stacked_when_enforced() {
    stack(true, false).await;
    assert!(logs_contain("name=HttpsRedirect"));
    assert!(logs_contain("name=SecurityHeaders"));
}

#[tokio::test]
#[serial]
#[traced_test]
async fn the_redirect_is_not_stacked_when_not_enforced() {
    stack(false, false).await;
    assert!(!logs_contain("name=HttpsRedirect"));
    assert!(logs_contain("name=SecurityHeaders"));
}

// Without the `acme` feature Runique can't serve TLS itself: the flag
// alone drops nothing.
#[cfg(not(feature = "acme"))]
#[tokio::test]
#[serial]
#[traced_test]
async fn the_acme_flag_alone_does_not_drop_the_redirect() {
    stack(true, true).await;
    assert!(logs_contain("name=HttpsRedirect"));
}

#[cfg(feature = "acme")]
#[tokio::test]
#[serial]
#[traced_test]
async fn the_redirect_is_not_stacked_alongside_acme() {
    stack(true, true).await;
    assert!(!logs_contain("name=HttpsRedirect"));
    assert!(logs_contain("name=SecurityHeaders"));
}
