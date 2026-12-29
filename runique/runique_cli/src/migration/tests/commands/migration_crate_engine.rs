//! The engine of the migration crate.
use std::fs;

use super::{
    super::*,
    plan_helpers::temp,
    test_engines::{block_on, paths},
};
use crate::master::{BuilderMaster, Command};

/// `makemigrations` on SQLite (`sqlite::memory:`), for a project cargo
/// describes as `metadata`, whose migration crate's `Cargo.toml` is
/// `manifest`.
fn run_described(metadata: serde_json::Value, manifest: &str) -> Result<()> {
    let (entities, migrations) = (temp("ent_engine_crate"), temp("mig_engine_crate"));
    fs::write(migrations.join("Cargo.toml"), manifest).unwrap();
    let result = block_on(
        BuilderMaster::new()
            .env(|key: &str| (key == "DATABASE_URL").then(|| "sqlite::memory:".to_string()))
            .cargo(move || Ok(metadata.to_string()))
            .execute(
                Command::MakeMigrations { force: false },
                Some(paths(
                    entities.to_str().unwrap(),
                    migrations.to_str().unwrap(),
                )),
            ),
    );
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );
    result
}

/// A migration crate, in cargo's description, asking `runique` for
/// `engines`.
fn migration_package(engines: &[&str]) -> serde_json::Value {
    serde_json::json!({ "name": "migration", "source": null, "dependencies": [
        { "name": "runique", "features": engines },
    ] })
}

/// The `Cargo.toml` of a migration crate asking `runique` for `engines`.
fn manifest_asking(engines: &[&str]) -> String {
    let features: Vec<String> = engines.iter().map(|engine| format!("{engine:?}")).collect();
    format!(
        "[package]\nname = \"migration\"\n\n[dependencies]\nrunique = {{ version = \"4.1\", features = [{}] }}\n",
        features.join(", ")
    )
}

/// A project compiled for every engine (`.env` alone decides at 3.1), with
/// `packages` beside `runique`.
fn every_engine_with(packages: &[serde_json::Value]) -> serde_json::Value {
    let mut all = vec![serde_json::json!({ "name": "runique", "id": "runique 4.1.0" })];
    all.extend(packages.iter().cloned());
    serde_json::json!({
        "packages": all,
        "resolve": { "nodes": [{ "id": "runique 4.1.0", "features": ["all-databases", "sqlite", "postgres", "mysql"] }] },
    })
}

fn assert_engine_changed(error: &anyhow::Error, asked: &str) {
    assert_eq!(
        error.to_string(),
        tf(
            runique_i18n::keys::cli::master::error::ENGINE_CHANGED,
            &["SQLite", "sqlite", asked]
        )
    );
}

// In the workspace, the crate builds with the app: cargo unifies the
// features, so what its own `Cargo.toml` names, an engine or none (as
// demo-app's), is not compared. The app's engine is checked at 3.1.
#[cfg(feature = "sqlite")]
#[test]
fn a_crate_in_the_workspace_builds_with_the_app() {
    for declared in [&["sqlite"][..], &["postgres"], &[]] {
        let manifest = manifest_asking(declared);
        run_described(every_engine_with(&[migration_package(declared)]), &manifest)
            .unwrap_or_else(|error| panic!("{declared:?}: {error}"));
    }
}

// Out of the workspace (a project without the workspace `runique new`
// writes): the crate's own `Cargo.toml` is read, cargo is not asked again,
// and its engine is checked the same way.
#[cfg(feature = "sqlite")]
#[test]
fn the_engine_of_a_crate_out_of_the_workspace_is_read_from_its_manifest() {
    run_described(every_engine_with(&[]), &manifest_asking(&["sqlite"])).unwrap();

    let error = run_described(every_engine_with(&[]), &manifest_asking(&["mysql"])).unwrap_err();
    assert_engine_changed(&error, "mysql");

    let error =
        run_described(every_engine_with(&[]), "[package]\nname = \"migration\"\n").unwrap_err();
    assert_engine_changed(&error, "-");
}

// Out of the workspace, a `Cargo.toml` that is not TOML: its reason is told
// at 3.3, after the refusals that come before it. A project whose `runique`
// is missing is still told so first.
#[cfg(feature = "sqlite")]
#[test]
fn a_manifest_that_cannot_be_read_is_told_after_the_refusals_before_it() {
    let broken = "[dependencies\nrunique =";
    let error = run_described(every_engine_with(&[]), broken).unwrap_err();
    assert!(error.to_string().contains("Cargo.toml"), "{error}");
    assert!(
        !error.to_string().contains("SQLite"),
        "the engine is not compared: {error}"
    );

    let error = run_described(
        serde_json::json!({ "packages": [], "resolve": { "nodes": [] } }),
        broken,
    )
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        t(runique_i18n::keys::cli::master::error::PROJECT_PK_NO_RUNIQUE)
    );
}
