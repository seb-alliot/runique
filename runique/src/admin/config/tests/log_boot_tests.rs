use serial_test::serial;
use tracing::Level;
use tracing_test::traced_test;

use super::AdminStaging;
use crate::{
    admin::builder::model_admin::ModelAdmin,
    auth::{
        gate::test_support::fixtures::note::{Column, Entity},
        login_guard::LoginGuard,
    },
    log::{RuniqueLog, log_init, reset_log_for_test},
    security::RateLimiter,
    translation::t,
};

fn no_guard() -> String {
    t(runique_i18n::keys::admin::log::BOOT_NO_GUARD).into_owned()
}

fn options_without_effect() -> String {
    t(runique_i18n::keys::admin::log::BOOT_OPTIONS_WITHOUT_EFFECT).into_owned()
}

fn registry_channel(level: Option<Level>) {
    reset_log_for_test();
    log_init(match level {
        Some(level) => RuniqueLog::new().builder(|b| b.registry(level)),
        None => RuniqueLog::new(),
    });
}

fn with_notes(model: ModelAdmin<Entity>) -> AdminStaging {
    AdminStaging::new().site(|site| site.register(model))
}

// `logs_contain("")` is false on a silent log, so the negative tests below
// would pass on an empty text: each warning has a text of its own.
#[test]
fn each_warning_has_a_text_of_its_own() {
    assert!(!no_guard().is_empty());
    assert!(!options_without_effect().is_empty());
    assert_ne!(no_guard(), options_without_effect());
}

#[traced_test]
#[test]
#[serial]
fn a_production_sign_in_without_any_limit_is_warned() {
    registry_channel(None);
    AdminStaging::new().log_boot(false);
    reset_log_for_test();
    assert!(logs_contain(&no_guard()));
}

#[traced_test]
#[test]
#[serial]
fn development_is_not_warned_of_the_missing_limit() {
    registry_channel(None);
    AdminStaging::new().log_boot(true);
    reset_log_for_test();
    assert!(!logs_contain(&no_guard()));
}

#[traced_test]
#[test]
#[serial]
fn a_login_guard_alone_is_enough() {
    registry_channel(None);
    AdminStaging::new()
        .with_login_guard(LoginGuard::new())
        .log_boot(false);
    reset_log_for_test();
    assert!(!logs_contain(&no_guard()));
}

#[traced_test]
#[test]
#[serial]
fn a_rate_limiter_alone_is_enough() {
    registry_channel(None);
    AdminStaging::new()
        .with_rate_limiter(RateLimiter::new())
        .log_boot(false);
    reset_log_for_test();
    assert!(!logs_contain(&no_guard()));
}

#[traced_test]
#[test]
#[serial]
fn both_limits_together_are_not_warned() {
    registry_channel(None);
    AdminStaging::new()
        .with_login_guard(LoginGuard::new())
        .with_rate_limiter(RateLimiter::new())
        .log_boot(false);
    reset_log_for_test();
    assert!(!logs_contain(&no_guard()));
}

#[traced_test]
#[test]
#[serial]
fn an_option_no_page_reads_is_warned_with_its_name() {
    registry_channel(None);
    with_notes(ModelAdmin::<Entity>::new().list(|l| l.links([Column::Id]))).log_boot(true);
    reset_log_for_test();
    assert!(logs_contain(&options_without_effect()));
    assert!(logs_contain("options=links"));
}

#[traced_test]
#[test]
#[serial]
fn a_model_without_such_options_is_not_warned() {
    registry_channel(None);
    with_notes(ModelAdmin::<Entity>::new()).log_boot(true);
    reset_log_for_test();
    assert!(!logs_contain(&options_without_effect()));
    assert!(!logs_contain("options="));
}

#[traced_test]
#[test]
#[serial]
fn the_registry_channel_traces_what_the_admin_serves() {
    registry_channel(Some(Level::INFO));
    with_notes(ModelAdmin::<Entity>::new().list(|l| l.display([Column::Id])))
        .page_size(7)
        .log_boot(true);
    reset_log_for_test();
    assert!(logs_contain(&t(runique_i18n::keys::admin::log::BOOT_ADMIN)));
    assert!(logs_contain("page_size=7"));
    assert!(logs_contain(&t(runique_i18n::keys::admin::log::BOOT_MODEL)));
    assert!(logs_contain("key=\"notes\"") || logs_contain("key=notes"));
}

#[traced_test]
#[test]
#[serial]
fn the_registry_channel_off_traces_nothing_of_the_admin() {
    registry_channel(None);
    with_notes(ModelAdmin::<Entity>::new())
        .page_size(7)
        .log_boot(true);
    reset_log_for_test();
    assert!(!logs_contain(&t(
        runique_i18n::keys::admin::log::BOOT_ADMIN
    )));
    assert!(!logs_contain("page_size=7"));
    assert!(!logs_contain(&t(
        runique_i18n::keys::admin::log::BOOT_MODEL
    )));
}
