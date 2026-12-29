use axum::http::{HeaderValue, Request, request::Parts};
use serial_test::serial;
use tracing::Level;
use tracing_test::traced_test;

use super::log_refused_origin;
use crate::{
    config::server::headers::CorsConfig,
    log::{RuniqueLog, log_init, reset_log_for_test},
    translation::t,
};
use runique_i18n::keys::framework::middleware::log::{CORS_ACTIVE, CORS_ORIGIN_REFUSED};

fn request_to(host: &str) -> Parts {
    Request::builder()
        .uri("/reset/secret-token")
        .header("host", host)
        .body(())
        .unwrap()
        .into_parts()
        .0
}

fn log_cors() {
    reset_log_for_test();
    log_init(RuniqueLog::new().middleware(|m| m.cors(Level::INFO)));
}

#[traced_test]
#[test]
#[serial]
fn a_refused_origin_is_said_without_the_secrets_of_the_path() {
    log_cors();
    let origin = HeaderValue::from_static("https://evil.example");
    log_refused_origin(&origin, &request_to("app.example"));
    reset_log_for_test();
    assert!(logs_contain(&t(CORS_ORIGIN_REFUSED)));
    assert!(logs_contain("https://evil.example"));
    assert!(!logs_contain("secret-token"));
}

#[traced_test]
#[test]
#[serial]
fn the_site_s_own_forms_and_a_channel_left_off_say_nothing() {
    log_cors();
    let own = HeaderValue::from_static("https://app.example");
    log_refused_origin(&own, &request_to("app.example"));
    reset_log_for_test();
    let other = HeaderValue::from_static("https://evil.example");
    log_refused_origin(&other, &request_to("app.example"));
    CorsConfig::default()
        .origin("https://app.example")
        .log_active();
    assert!(!logs_contain(&t(CORS_ORIGIN_REFUSED)));
    assert!(!logs_contain(&t(CORS_ACTIVE)));
}

#[traced_test]
#[test]
#[serial]
fn the_allowed_origins_are_said_at_startup() {
    log_cors();
    CorsConfig::default()
        .origin("https://a.example")
        .origin("https://b.example")
        .allow_credentials(true)
        .log_active();
    reset_log_for_test();
    assert!(logs_contain(&t(CORS_ACTIVE)));
    assert!(logs_contain("https://a.example, https://b.example"));
    assert!(logs_contain("credentials=true"));
}
