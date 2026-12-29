use std::collections::HashMap;

use axum::http::StatusCode;
use tracing::Level;
use tracing_test::traced_test;

use super::status_icon;
use crate::middleware::errors::error_pages::log_runique_error;
use crate::{
    errors::{RequestSnapshot, RuniqueError},
    log::{RuniqueLog, log_init, reset_log_for_test},
};

#[test]
fn each_status_family_has_its_own_icon() {
    assert_eq!(status_icon(StatusCode::NOT_FOUND), "🔍");
    assert_eq!(status_icon(StatusCode::TOO_MANY_REQUESTS), "⏳");
    assert_eq!(status_icon(StatusCode::SERVICE_UNAVAILABLE), "⏳");
}

#[test]
fn any_other_status_has_the_warning_icon() {
    for status in [
        StatusCode::OK,
        StatusCode::BAD_REQUEST,
        StatusCode::FORBIDDEN,
        StatusCode::INTERNAL_SERVER_ERROR,
        StatusCode::BAD_GATEWAY,
    ] {
        assert_eq!(status_icon(status), "⚠️", "{status}");
    }
}

fn snapshot(path: &str) -> RequestSnapshot {
    RequestSnapshot {
        method: "GET".to_string(),
        path: path.to_string(),
        query: None,
        headers: HashMap::new(),
    }
}

#[traced_test]
#[test]
#[serial_test::serial]
fn a_critical_error_is_always_logged_whatever_the_log_config() {
    reset_log_for_test();
    log_init(RuniqueLog::new());
    log_runique_error(&RuniqueError::Internal, &snapshot("/critical-path"));
    assert!(logs_contain("/critical-path"));
    reset_log_for_test();
}

#[traced_test]
#[test]
#[serial_test::serial]
fn a_handled_error_is_logged_only_when_errors_http_is_set() {
    reset_log_for_test();
    log_init(RuniqueLog::new());
    log_runique_error(&RuniqueError::NotFound, &snapshot("/handled-off"));
    log_runique_error(&RuniqueError::Forbidden, &snapshot("/handled-off"));
    assert!(!logs_contain("/handled-off"));

    reset_log_for_test();
    log_init(RuniqueLog::new().errors(|e| e.http(Level::WARN)));
    log_runique_error(&RuniqueError::NotFound, &snapshot("/handled-on"));
    assert!(logs_contain("/handled-on"));
    reset_log_for_test();
}
