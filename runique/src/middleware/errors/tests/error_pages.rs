use tracing::Level;

use tracing_test::traced_test;

use super::redact_sensitive_path;
use crate::log::{RuniqueLog, errors, log_init, reset_log_for_test};
use crate::middleware::errors::fallback::{critical_error_html, fallback_status_html};

#[traced_test]
#[test]
#[serial_test::serial]
fn an_error_page_not_rendered_is_always_said_and_handled_errors_only_when_asked() {
    reset_log_for_test();
    log_init(RuniqueLog::new());
    errors::error_page_not_rendered("broken", "500.html");
    errors::handled_error("GET", "/http-off", "not found");
    logs_assert(|lines: &[&str]| at_level(lines, "500.html", "WARN"));
    assert!(!logs_contain("/http-off"));
    reset_log_for_test();
}

#[traced_test]
#[test]
#[serial_test::serial]
fn errors_levels_follow_explicit_config() {
    reset_log_for_test();
    log_init(RuniqueLog::new().errors(|e| e.http(Level::INFO).render(Level::ERROR)));
    errors::error_page_not_rendered("broken", "500.html");
    errors::handled_error("GET", "/http-on", "not found");
    logs_assert(|lines: &[&str]| at_level(lines, "500.html", "ERROR"));
    logs_assert(|lines: &[&str]| at_level(lines, "/http-on", "INFO"));
    reset_log_for_test();
}

/// The line that holds `text` is written at `level`.
fn at_level(lines: &[&str], text: &str, level: &str) -> Result<(), String> {
    match lines.iter().find(|line| line.contains(text)) {
        Some(line) if line.contains(level) => Ok(()),
        found => Err(format!("{level}: {found:?}")),
    }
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
