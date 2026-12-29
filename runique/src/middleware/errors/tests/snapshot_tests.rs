use axum::http::{HeaderMap, HeaderValue, Method, Uri};

use super::snapshot_of;

#[test]
fn a_snapshot_keeps_the_request_without_its_secrets() {
    let mut headers = HeaderMap::new();
    for (name, value) in [
        ("accept", "text/html"),
        ("authorization", "Bearer s3cret"),
        ("cookie", "id=s3cret"),
        ("x-api-key", "s3cret"),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    headers.insert("x-raw", HeaderValue::from_bytes(b"\xff").unwrap());
    let uri = Uri::from_static("/reset/s3cret?token=s3cret");

    let shown = snapshot_of(&Method::POST, &uri, &headers);
    assert_eq!(shown.method, "POST");
    assert_eq!(shown.path, "/reset/[redacted]");
    assert_eq!(shown.query, None);
    assert_eq!(shown.headers.len(), 2);
    assert_eq!(shown.headers["accept"], "text/html");
    assert_eq!(shown.headers["x-raw"], "", "not text: left empty");
}

/// The router of one page behind the error middleware.
#[cfg(feature = "sqlite")]
async fn ask(path: &str) {
    use std::sync::Arc;

    use axum::{Extension, Router, body::Body, http::Request, middleware, routing::get};
    use tower::ServiceExt;

    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let engine = Arc::new(crate::engine::RuniqueEngine::new(
        crate::config::RuniqueConfig::default(),
        tera::Tera::default(),
        conn,
    ));
    let app = Router::new()
        .route("/reset/{token}", get(|| async { "ok" }))
        .layer(middleware::from_fn(super::error_handler_middleware))
        .layer(Extension(engine));
    let request = Request::builder().uri(path).body(Body::empty()).unwrap();
    app.oneshot(request).await.unwrap();
}

#[cfg(feature = "sqlite")]
#[tracing_test::traced_test]
#[tokio::test]
#[serial_test::serial]
async fn each_request_answered_is_said_with_its_status_when_asked() {
    use tracing::Level;

    use crate::log::{RuniqueLog, log_init, reset_log_for_test};
    let answered =
        crate::translation::t(runique_i18n::keys::framework::http::log::REQUEST_ANSWERED);
    reset_log_for_test();
    ask("/reset/secret-1").await;
    assert!(!logs_contain(&answered), "off until asked");

    log_init(RuniqueLog::new().errors(|e| e.request(Level::INFO)));
    ask("/reset/secret-2").await;
    assert!(logs_contain(&answered));
    assert!(logs_contain("status=200"));
    assert!(logs_contain("duration_ms="));
    // The status the visitor got, once the error page has replaced it.
    ask("/nowhere").await;
    assert!(logs_contain("status=404"));
    reset_log_for_test();
    assert!(!logs_contain("secret-"), "a token stays out of the logs");
}
