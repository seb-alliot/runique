use tracing::Level;
use tracing_test::traced_test;

use super::log_refusal;
use crate::log::{RuniqueLog, log_init, reset_log_for_test};

#[traced_test]
#[test]
#[serial_test::serial]
fn a_refusal_is_logged_only_when_the_csrf_channel_is_set() {
    let reason = runique_i18n::keys::framework::csrf::log::REASON_NOT_A_FORM;

    reset_log_for_test();
    log_init(RuniqueLog::new());
    log_refusal("/csrf-off", reason);
    assert!(!logs_contain("/csrf-off"));

    reset_log_for_test();
    log_init(RuniqueLog::new().middleware(|m| m.csrf(Level::WARN)));
    log_refusal("/csrf-on", reason);
    assert!(logs_contain("/csrf-on"));
    reset_log_for_test();
}
