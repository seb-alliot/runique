//! `makemigrations` reads the database first.
use std::{fs, path::Path};

use super::{
    super::*,
    plan_helpers::{files_beside_manifest, temp},
    test_engines::paths,
};
use crate::{
    master::{BuilderMaster, Command},
    migration::builder_data::read::collect_data::snapshots::*,
};

/// Cargo's description of a project whose `runique` has `features`, as the
/// command would get it from `cargo metadata`.
fn project_with(features: &'static [&'static str]) -> impl FnOnce() -> Result<String> {
    move || Ok(metadata_with(features))
}

/// Cargo's description of a project whose `runique` has `features`, with
/// its migration crate in the workspace, asking `runique` for the engines
/// among them, as `runique new` writes it.
pub(super) fn metadata_with(features: &[&str]) -> String {
    let engines: Vec<&str> = features
        .iter()
        .copied()
        .filter(|feature| ["sqlite", "postgres", "mysql"].contains(feature))
        .collect();
    serde_json::json!({
        "packages": [
            { "name": "runique", "id": "runique 4.1.0" },
            { "name": "migration", "id": "migration 0.1.0", "source": null, "dependencies": [
                { "name": "runique", "features": engines },
            ] },
        ],
        "resolve": { "nodes": [{ "id": "runique 4.1.0", "features": features }] },
    })
    .to_string()
}

#[cfg(feature = "sqlite")]
#[tokio::test]
async fn with_a_reachable_database_the_command_runs() {
    let (entities, migrations) = (temp("ent_db_ok"), temp("mig_db_ok"));
    let get = |key: &str| (key == "DATABASE_URL").then(|| "sqlite::memory:".to_string());

    let result = BuilderMaster::new()
        .env(get)
        .cargo(project_with(&["orm", "sqlite"]))
        .execute(
            Command::MakeMigrations { force: false },
            Some(paths(
                entities.to_str().unwrap(),
                migrations.to_str().unwrap(),
            )),
        )
        .await;
    // `run` creates the snapshot folder first: proof the command went on.
    let reached = Path::new(&snapshot_dir(migrations.to_str().unwrap())).exists();
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );

    result.unwrap();
    assert!(reached);
}

/// Nothing listens on port 1, and no folder holds the SQLite file: on each
/// engine the command stops before `run`, writes nothing, says the database
/// is unreachable, and its message never carries the password.
#[tokio::test]
async fn with_an_unreachable_database_nothing_is_written() {
    let missing_file = format!(
        "sqlite:///{}/no/such/dir/shop.db",
        temp("sqlite_ko").display()
    );
    let cases: [(String, &[&str]); 3] = [
        (
            "postgres://app:s3cr3t-Pw@127.0.0.1:1/shop?password=0ther-Pw".to_string(),
            &["orm", "postgres"],
        ),
        (
            "mysql://app:s3cr3t-Pw@127.0.0.1:1/shop?password=0ther-Pw".to_string(),
            &["orm", "mysql"],
        ),
        (missing_file, &["orm", "sqlite"]),
    ];
    let prefix = tf(
        runique_i18n::keys::cli::master::error::DATABASE_UNREACHABLE,
        &["@@"],
    )
    .split("@@")
    .next()
    .unwrap()
    .to_string();
    for (url, features) in cases {
        let (entities, migrations) = (temp("ent_db_ko"), temp("mig_db_ko"));
        let metadata = metadata_with(features);
        let shown = url.clone();
        let get = move |key: &str| (key == "DATABASE_URL").then(|| shown.clone());

        let error = BuilderMaster::new()
            .env(get)
            .cargo(move || Ok(metadata))
            .execute(
                Command::MakeMigrations { force: false },
                Some(paths(
                    entities.to_str().unwrap(),
                    migrations.to_str().unwrap(),
                )),
            )
            .await
            .unwrap_err();
        let written = files_beside_manifest(&migrations);
        let _ = (
            fs::remove_dir_all(&entities),
            fs::remove_dir_all(&migrations),
        );

        let message = format!("{error:#}");
        assert!(message.starts_with(&prefix), "{url}: {message}");
        assert!(message.len() > prefix.len(), "{url}: the cause is told");
        assert_eq!(written, 0, "{url}: {message}");
        assert!(!message.contains("s3cr3t-Pw"), "{url}: {message}");
        assert!(!message.contains("0ther-Pw"), "{url}: {message}");
    }
}

/// `.env` asks for SQLite, the project is compiled for PostgreSQL: the command
/// stops before it connects, and writes nothing.
#[tokio::test]
async fn an_engine_the_project_is_not_compiled_for_stops_the_command() {
    let (entities, migrations) = (temp("ent_engine_ko"), temp("mig_engine_ko"));
    let get = |key: &str| (key == "DATABASE_URL").then(|| "sqlite::memory:".to_string());

    let error = BuilderMaster::new()
        .env(get)
        .cargo(project_with(&["orm", "postgres"]))
        .execute(
            Command::MakeMigrations { force: false },
            Some(paths(
                entities.to_str().unwrap(),
                migrations.to_str().unwrap(),
            )),
        )
        .await
        .unwrap_err()
        .to_string();
    let written = files_beside_manifest(&migrations);
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );

    assert_eq!(
        error,
        tf(
            runique_i18n::keys::cli::master::error::ENGINE_NOT_IN_FEATURES,
            &["SQLite", "postgres", "SQLite", "sqlite"]
        )
    );
    assert_eq!(written, 0);
}

/// Cargo can't describe the project: the command stops there, with cargo's
/// reason, and writes nothing.
#[tokio::test]
async fn without_cargo_s_answer_the_command_stops() {
    let (entities, migrations) = (temp("ent_cargo_ko"), temp("mig_cargo_ko"));
    let get = |key: &str| (key == "DATABASE_URL").then(|| "sqlite::memory:".to_string());

    let error = BuilderMaster::new()
        .env(get)
        .cargo(|| anyhow::bail!("no Cargo.toml here"))
        .execute(
            Command::MakeMigrations { force: false },
            Some(paths(
                entities.to_str().unwrap(),
                migrations.to_str().unwrap(),
            )),
        )
        .await
        .unwrap_err()
        .to_string();
    let written = files_beside_manifest(&migrations);
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );

    assert_eq!(error, "no Cargo.toml here");
    assert_eq!(written, 0);
}
