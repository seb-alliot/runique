use axum::Router;
use serial_test::serial;
use tracing::Level;
use tracing_test::traced_test;

use super::{MiddlewareEntry, check_slots, log_stack};
use crate::log::{RuniqueLog, log_init, reset_log_for_test};

fn entry(slot: u16, name: &'static str) -> MiddlewareEntry {
    MiddlewareEntry {
        slot,
        name,
        apply: Box::new(|router: Router| router),
    }
}

#[test]
fn two_middlewares_on_one_slot_are_refused_by_name_and_slot() {
    let refusal = check_slots(&[entry(5, "Early"), entry(70, "Alpha"), entry(70, "Beta")])
        .unwrap_err()
        .to_string();
    assert!(refusal.contains("Alpha"), "{refusal}");
    assert!(refusal.contains("Beta"), "{refusal}");
    assert!(refusal.contains("70"), "{refusal}");
    assert!(!refusal.contains("Early"), "{refusal}");
}

#[test]
fn a_collision_is_found_wherever_the_entries_are() {
    let refusal = check_slots(&[entry(70, "Alpha"), entry(5, "Early"), entry(70, "Beta")])
        .unwrap_err()
        .to_string();
    assert!(
        refusal.contains("Alpha") && refusal.contains("Beta"),
        "{refusal}"
    );
}

#[test]
fn distinct_slots_pass() {
    assert!(check_slots(&[]).is_ok());
    assert!(check_slots(&[entry(5, "Early")]).is_ok());
    assert!(check_slots(&[entry(5, "Early"), entry(6, "Next"), entry(70, "Late")]).is_ok());
}

#[traced_test]
#[test]
#[serial]
fn the_stack_is_traced_on_the_middleware_channel() {
    reset_log_for_test();
    log_init(RuniqueLog::new().builder(|b| b.middleware(Level::INFO)));
    log_stack(&[entry(7, "Seven"), entry(9, "Nine")]);
    reset_log_for_test();
    assert!(logs_contain(&crate::translation::t(
        runique_i18n::keys::framework::middleware::log::MIDDLEWARE_STACK
    )));
    assert!(logs_contain("count=2"));
    assert!(logs_contain("slot=7"));
    assert!(logs_contain("name=Seven"));
    assert!(logs_contain("slot=9"));
    assert!(logs_contain("name=Nine"));
}

#[traced_test]
#[test]
#[serial]
fn the_stack_is_not_traced_when_the_channel_is_off() {
    reset_log_for_test();
    log_init(RuniqueLog::new());
    log_stack(&[entry(7, "Seven")]);
    reset_log_for_test();
    assert!(!logs_contain("name=Seven"));
    assert!(!logs_contain(&crate::translation::t(
        runique_i18n::keys::framework::middleware::log::MIDDLEWARE_STACK
    )));
}
