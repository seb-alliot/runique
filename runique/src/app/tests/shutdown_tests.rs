use std::time::Duration;

use serial_test::serial;
use tokio::time::timeout;

use super::shutdown_signal;

/// Whether `shutdown_signal` resolves after `signal` is sent to this
/// process. Without a signal it must still be waiting: the first poll also
/// installs the handlers, so that the signal below never reaches the
/// default action, which would end the test process.
async fn resolves_after(signal: libc::c_int) -> (bool, bool) {
    let mut stop = Box::pin(shutdown_signal());
    let waits_without_signal = timeout(Duration::from_millis(200), &mut stop)
        .await
        .is_err();
    // SAFETY: `kill` on our own pid with a plain signal number.
    let sent = unsafe { libc::kill(libc::getpid(), signal) };
    assert_eq!(sent, 0, "kill failed");
    let resolved = timeout(Duration::from_secs(5), &mut stop).await.is_ok();
    (waits_without_signal, resolved)
}

// Serial: a signal goes to the whole process, so any other waiting
// `shutdown_signal` would resolve with it.
#[tokio::test]
#[serial]
async fn it_waits_for_a_signal_then_stops_on_sigterm() {
    assert_eq!(resolves_after(libc::SIGTERM).await, (true, true));
}

#[tokio::test]
#[serial]
async fn it_waits_for_a_signal_then_stops_on_ctrl_c() {
    assert_eq!(resolves_after(libc::SIGINT).await, (true, true));
}
