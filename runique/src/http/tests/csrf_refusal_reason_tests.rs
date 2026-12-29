use std::sync::Arc;

use axum::http::{HeaderValue, Method};
use tower_sessions::{MemoryStore, Session};
use tracing::Level;
use tracing_test::traced_test;

use super::Request;
use crate::{
    config::RuniqueConfig,
    engine::RuniqueEngine,
    forms::{
        constants::FORM_NAME_KEY,
        form::Forms,
        traits::runique_form::{FormAccess, RuniqueForm},
    },
    log::{RuniqueLog, log_init, reset_log_for_test},
    security::csrf::{CSRF_TOKEN_KEY, CsrfToken},
    translation::t,
};
use runique_i18n::keys::framework::csrf::log::{REASON_FORM_MISMATCH, REASON_FORM_MISSING};

struct ProbeForm {
    form: Forms,
}

impl FormAccess for ProbeForm {
    fn register_fields(_form: &mut Forms) {}
    crate::impl_form_access!();
}

impl RuniqueForm for ProbeForm {}

/// A POST of the form `probe` whose token is wrong (`csrf_valid` false),
/// with or without a token in the body and in the `X-CSRF-Token` header.
async fn refused_form(in_body: bool, in_header: bool) -> ProbeForm {
    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let engine = Arc::new(RuniqueEngine::new(
        RuniqueConfig::default(),
        tera::Tera::default(),
        conn,
    ));
    let mut req = Request::new(
        engine,
        Session::new(None, Arc::new(MemoryStore::default()), None),
        CsrfToken("ab".repeat(32)),
        Method::POST,
    );
    req.prisme
        .data
        .insert(FORM_NAME_KEY.to_string(), "probe".to_string());
    if in_body {
        req.prisme
            .data
            .insert(CSRF_TOKEN_KEY.to_string(), "forged".to_string());
    }
    if in_header {
        req.headers
            .insert("x-csrf-token", HeaderValue::from_static("forged"));
    }
    req.form::<ProbeForm>("probe")
}

fn log_csrf() {
    reset_log_for_test();
    log_init(RuniqueLog::new().middleware(|m| m.csrf(Level::WARN)));
}

#[traced_test]
#[tokio::test]
#[serial_test::serial]
async fn a_token_in_the_body_only_is_a_mismatch() {
    log_csrf();
    let form = refused_form(true, false).await;
    assert!(logs_contain(&t(REASON_FORM_MISMATCH)));
    assert!(!logs_contain(&t(REASON_FORM_MISSING)));
    assert!(form.forms().force_invalid);
    reset_log_for_test();
}

#[traced_test]
#[tokio::test]
#[serial_test::serial]
async fn a_token_in_the_header_only_is_a_mismatch() {
    log_csrf();
    let form = refused_form(false, true).await;
    assert!(logs_contain(&t(REASON_FORM_MISMATCH)));
    assert!(!logs_contain(&t(REASON_FORM_MISSING)));
    assert!(form.forms().force_invalid);
    reset_log_for_test();
}

#[traced_test]
#[tokio::test]
#[serial_test::serial]
async fn a_token_in_both_is_a_mismatch() {
    log_csrf();
    refused_form(true, true).await;
    assert!(logs_contain(&t(REASON_FORM_MISMATCH)));
    assert!(!logs_contain(&t(REASON_FORM_MISSING)));
    reset_log_for_test();
}

#[traced_test]
#[tokio::test]
#[serial_test::serial]
async fn no_token_at_all_is_missing() {
    log_csrf();
    let form = refused_form(false, false).await;
    assert!(logs_contain(&t(REASON_FORM_MISSING)));
    assert!(!logs_contain(&t(REASON_FORM_MISMATCH)));
    assert!(form.forms().force_invalid);
    reset_log_for_test();
}

#[traced_test]
#[tokio::test]
#[serial_test::serial]
async fn a_page_rendered_is_said_when_its_channel_is_on() {
    use runique_i18n::keys::framework::http::log::PAGE_RENDERED;
    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let mut tera = tera::Tera::default();
    tera.add_raw_template("seen.html", "seen").unwrap();
    let mut req = Request::new(
        Arc::new(RuniqueEngine::new(RuniqueConfig::default(), tera, conn)),
        Session::new(None, Arc::new(MemoryStore::default()), None),
        CsrfToken("ab".repeat(32)),
        Method::GET,
    );
    reset_log_for_test();
    assert!(req.render("seen.html").is_ok());
    assert!(!logs_contain(&t(PAGE_RENDERED)), "off until asked");

    log_init(RuniqueLog::new().templates(|l| l.render(Level::INFO)));
    assert!(req.render("seen.html").is_ok());
    reset_log_for_test();
    assert!(logs_contain(&t(PAGE_RENDERED)));
    assert!(logs_contain("seen.html"));
}
