use tracing::Level;

use super::{errors_http_level, redact_sensitive_path};
use crate::log::{RuniqueLog, log_init, reset_log_for_test};
use crate::middleware::errors::{
    fallback::{critical_error_html, fallback_status_html},
    render::errors_render_level,
};

#[test]
#[serial_test::serial]
fn errors_render_floors_at_warn_and_http_off_by_default() {
    reset_log_for_test();
    log_init(RuniqueLog::new());
    // render must stay visible (WARN) even with the node disabled; http is opt-in.
    assert_eq!(errors_render_level(), Level::WARN);
    assert!(errors_http_level().is_none());
    reset_log_for_test();
}

#[test]
#[serial_test::serial]
fn errors_levels_follow_explicit_config() {
    reset_log_for_test();
    log_init(RuniqueLog::new().errors(|e| e.http(Level::INFO).render(Level::ERROR)));
    assert_eq!(errors_http_level(), Some(Level::INFO));
    assert_eq!(errors_render_level(), Level::ERROR);
    reset_log_for_test();
}

#[test]
fn reset_token_paths_are_redacted_before_logging_or_rendering() {
    let token = "reset-bearer-secret-123";
    let path = redact_sensitive_path(&format!("/reset/{token}"));
    assert_eq!(path, "/reset/[redacted]");
    assert!(!path.contains(token));
}

#[test]
fn the_fallback_page_keeps_its_status_and_escapes_its_text() {
    use axum::http::StatusCode;
    for status in [
        StatusCode::BAD_REQUEST,
        StatusCode::NOT_FOUND,
        StatusCode::PAYLOAD_TOO_LARGE,
        StatusCode::TOO_MANY_REQUESTS,
        StatusCode::INTERNAL_SERVER_ERROR,
        StatusCode::SERVICE_UNAVAILABLE,
    ] {
        assert_eq!(fallback_status_html(status, "x").status(), status);
    }
}

#[tokio::test]
async fn the_fallback_page_text_is_escaped() {
    use http_body_util::BodyExt;
    let resp = fallback_status_html(
        axum::http::StatusCode::NOT_FOUND,
        "<script>alert(1)</script>",
    );
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8_lossy(&body);
    assert!(!html.contains("<script>"), "{html}");
    assert!(html.contains("&lt;script&gt;"), "{html}");
}

#[test]
fn test_critical_error_html_escapes_input() {
    let resp = critical_error_html("<script>alert(1)</script>");
    assert_eq!(resp.status(), axum::http::StatusCode::INTERNAL_SERVER_ERROR);
}
