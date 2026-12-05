//! Alone in its process: the global subscriber installs once, and
//! `RUNIQUE_ENV` is read once. Production: the default level is `warn`, and
//! the CLI's `init_logging` installs what `RUNIQUE_LOG_FILE` asks for. Its
//! twin, `log_subscriber_dev.rs`, is the other side.
use std::path::Path;

use runique::log::{RuniqueLog, init_logging};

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
fn in_production_the_subscriber_keeps_warn_and_the_cli_installs_the_env_file() {
    let dir = std::env::temp_dir().join(format!("runique_log_prod_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    unsafe {
        std::env::set_var("RUNIQUE_ENV", "prod");
        std::env::set_var("DEBUG", "false");
        std::env::remove_var("RUST_LOG");
        std::env::set_var("RUNIQUE_LOG_FILE", dir.join("env.log"));
    }
    assert!(!runique::config::env::is_dev());
    assert!(!runique::config::env::is_debug());

    let guards = init_logging();
    assert_eq!(
        guards.len(),
        1,
        "stdout holds no guard, the file of RUNIQUE_LOG_FILE holds one"
    );

    tracing::warn!("marker-warn-prod");
    tracing::info!("marker-info-prod");
    tracing::debug!("marker-debug-prod");

    // A second installation is refused, and says so without any guard.
    assert!(init_logging().is_empty());
    drop(guards);

    let content = read_files(&dir, "env.log");
    assert!(content.contains("marker-warn-prod"), "{content}");
    assert!(
        !content.contains("marker-info-prod"),
        "info passed: {content}"
    );
    assert!(
        !content.contains("marker-debug-prod"),
        "debug passed: {content}"
    );

    // `dev()` changes nothing in production.
    let log = RuniqueLog::new()
        .db(|d| d.connect(tracing::Level::WARN))
        .dev();
    assert_eq!(
        log.db.as_ref().and_then(|d| d.connect),
        Some(tracing::Level::WARN)
    );
    assert!(log.forms.is_none() && log.builder.is_none() && log.errors.is_none());
    let _ = std::fs::remove_dir_all(&dir);
}
