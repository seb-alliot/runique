//! Alone in its process: the global subscriber installs once, so the app
//! built here is the first to install it and keeps the writers of its files.
#[allow(dead_code)]
#[path = "../helpers/mod.rs"]
mod helpers;

use runique::{
    app::RuniqueApp,
    config::RuniqueConfig,
    log::{LogOutput, LogRotation},
};

use crate::helpers::db::fresh_db;

#[tokio::test]
async fn the_app_keeps_the_writers_of_its_log_files() {
    let dir = std::env::temp_dir().join(format!("runique_guards_{}", std::process::id()));
    let from_env =
        usize::from(std::env::var_os("RUNIQUE_LOG_FILE").is_some_and(|path| !path.is_empty()));
    let mut config = RuniqueConfig::from_env();
    config.dev = true;
    config.server.tls.certificate.automatic = false;
    config.server.security.secret_key =
        "a-long-enough-test-secret-key-for-production-0123456789".into();

    let app = RuniqueApp::builder(config)
        .with_database(fresh_db().await)
        .with_log(|l| {
            l.output(LogOutput::file(dir.join("app.log")).rotation(LogRotation::Never))
                .output(LogOutput::file(dir.join("app.json")).rotation(LogRotation::Never))
        })
        .static_files(|s| s.enabled(false))
        .build()
        .await
        .expect("app builds");
    assert_eq!(app._log_guards.len(), 2 + from_env);
    drop(app);
    let _ = std::fs::remove_dir_all(&dir);
}
