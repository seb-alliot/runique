//! Alone in its process: the global subscriber installs once, and
//! `RUNIQUE_ENV` is read once. Development without `DEBUG`: the default level
//! is `info`, the `debug` lines of Runique also pass, and `RUNIQUE_LOG_FILE`
//! adds a file next to the configured one.
//! Its twin, `log_subscriber_prod.rs`, is the other side.
use std::path::Path;

use runique::log::{LogOutput, LogRotation, RuniqueLog};

/// What every file of `dir` whose name starts with `prefix` holds (a daily
/// file carries the date after its name).
fn read_files(dir: &Path, prefix: &str) -> String {
    let mut all = String::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        if entry.file_name().to_string_lossy().starts_with(prefix) {
            all.push_str(&std::fs::read_to_string(entry.path()).unwrap());
        }
    }
    all
}

#[test]
fn in_development_the_subscriber_lets_the_debug_of_runique_through_and_writes_both_files() {
    let dir = std::env::temp_dir().join(format!("runique_log_dev_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // Nothing has read the environment yet: this process is the only one that
    // can, and no other test of it runs beside this one.
    unsafe {
        std::env::set_var("RUNIQUE_ENV", "dev");
        std::env::set_var("DEBUG", "false");
        std::env::remove_var("RUST_LOG");
        std::env::set_var("RUNIQUE_LOG_FILE", dir.join("env.log"));
    }
    assert!(runique::config::env::is_dev());
    assert!(!runique::config::env::is_debug());

    let log =
        RuniqueLog::new().output(LogOutput::file(dir.join("app.log")).rotation(LogRotation::Never));
    let guards = log.init_subscriber();
    assert_eq!(
        guards.len(),
        2,
        "the configured file and the one of RUNIQUE_LOG_FILE each hold a guard"
    );

    tracing::info!("marker-info-dev");
    tracing::debug!("marker-debug-dev");
    tracing::debug!(target: "runique::log::forms", "marker-debug-runique");
    tracing::trace!(target: "runique::log::forms", "marker-trace-runique");

    // A second installation is refused, and says so without any guard.
    assert!(RuniqueLog::new().init_subscriber().is_empty());
    drop(guards);

    for (name, content) in [
        ("app.log", read_files(&dir, "app.log")),
        ("env.log", read_files(&dir, "env.log")),
    ] {
        for passes in ["marker-info-dev", "marker-debug-runique"] {
            assert!(content.contains(passes), "{name} lacks {passes}: {content}");
        }
        for stays_out in ["marker-debug-dev", "marker-trace-runique"] {
            assert!(
                !content.contains(stays_out),
                "{name} is too permissive, {stays_out} passed: {content}"
            );
        }
    }

    // `dev()` is on in this process: every category, at DEBUG.
    let dev = RuniqueLog::new()
        .db(|d| d.connect(tracing::Level::WARN))
        .dev();
    assert_eq!(
        dev.db.as_ref().and_then(|d| d.connect),
        Some(tracing::Level::DEBUG)
    );
    assert!(dev.forms.is_some() && dev.builder.is_some() && dev.errors.is_some());
    let _ = std::fs::remove_dir_all(&dir);
}
