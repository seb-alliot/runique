//! The project, before anything is read.
use runique_i18n::keys::cli::makemigrations::error as key;
use sea_orm::{ActiveModelTrait, EntityTrait, Schema, Set};
use sea_orm_migration::seaql_migrations;

use super::{
    super::*,
    refusal_messages::{around, run_raw},
};

// Whatever cargo says that doesn't show `runique` with its features, the
// command stops with the same message, before it reads or writes a file.
fn a_project_without_runique_is_refused_before_anything_is_written(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    let before = dir.entries();
    let features = serde_json::json!(engine.features);

    let descriptions = [
        serde_json::json!({
            "packages": [{ "name": "serde", "id": "a" }],
            "resolve": { "nodes": [{ "id": "a", "features": features }] },
        }),
        serde_json::json!({
            "packages": [{ "name": "runique", "id": "r" }],
            "resolve": { "nodes": [{ "id": "other", "features": features }] },
        }),
        serde_json::json!({
            "packages": [{ "name": "runique", "id": "r" }],
            "resolve": { "nodes": [{ "id": "r" }] },
        }),
        serde_json::json!({
            "packages": [{ "name": "runique" }],
            "resolve": { "nodes": [{ "id": "r", "features": features }] },
        }),
        serde_json::json!({ "packages": [{ "name": "runique", "id": "r" }] }),
        serde_json::json!({}),
    ];
    for description in descriptions {
        let error = run_raw(
            &engine.url,
            description.to_string(),
            &entities,
            &path,
            false,
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            t(runique_i18n::keys::cli::master::error::PROJECT_PK_NO_RUNIQUE),
            "{description}"
        );
        assert_eq!(dir.entries(), before, "{description}");
    }

    // The same project, described whole.
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(generated(&path).len(), 1);
}
on_every_engine!(a_project_without_runique_is_refused_before_anything_is_written);

// What cargo answers is not JSON: its text is told, and nothing is written.
fn an_answer_of_cargo_that_is_not_json_is_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    let before = dir.entries();
    let (head, tail) = around(runique_i18n::keys::cli::master::error::PROJECT_PK_CARGO);

    for answer in ["not json", "", "{\"packages\": [", "[1, 2"] {
        let error = run_raw(&engine.url, answer.to_string(), &entities, &path, false).unwrap_err();
        let told = error.to_string();
        assert!(told.starts_with(&head), "{answer:?}: {told}");
        assert!(told.ends_with(&tail), "{answer:?}: {told}");
        assert!(told.len() > head.len() + tail.len(), "{answer:?}: no cause");
        assert_eq!(dir.entries(), before, "{answer:?}");
    }
}
on_every_engine!(an_answer_of_cargo_that_is_not_json_is_refused);

// A migration recorded by the database that `lib.rs` doesn't name: the
// command stops, naming every one of them, and writes nothing. Once `lib.rs`
// names them, it goes on.
fn a_migration_the_database_knows_and_lib_does_not_is_refused(engine: &TestEngine) {
    const KNOWN: &str = "m20260101_000000_create_notes_table";
    const OTHER: &str = "m20250101_000000_create_tags_table";

    let dir = TempDir::new();
    let url = engine.url.clone();
    let record = |versions: &'static [&'static str]| {
        block_on(async {
            let db = sea_orm::Database::connect(&url).await.unwrap();
            let mut table = Schema::new(db.get_database_backend())
                .create_table_from_entity(seaql_migrations::Entity);
            table.if_not_exists();
            db.execute(&table).await.unwrap();
            seaql_migrations::Entity::delete_many()
                .exec(&db)
                .await
                .unwrap();
            for version in versions {
                seaql_migrations::ActiveModel {
                    version: Set(version.to_string()),
                    applied_at: Set(0),
                }
                .insert(&db)
                .await
                .unwrap();
            }
            db.close().await.unwrap();
        });
    };

    let (entities, path) = project(&dir);
    fs::write(format!("{path}/lib.rs"), initial_lib()).unwrap();
    fs::write(format!("{entities}/user.rs"), USERS).unwrap();
    record(&[KNOWN, OTHER]);
    let before = dir.entries();

    let metadata = metadata_with(engine.features);
    let error = run_raw(&url, metadata.clone(), &entities, &path, false).unwrap_err();
    assert_eq!(
        error.to_string(),
        tf(
            key::APPLIED_UNKNOWN,
            &[format!("{OTHER}\n  {KNOWN}").as_str()]
        )
    );
    assert_eq!(dir.entries(), before);

    // One of the two named by `lib.rs`: only the other is told.
    fs::write(
        format!("{path}/lib.rs"),
        format!("mod {KNOWN};\n{}", initial_lib()),
    )
    .unwrap();
    fs::write(format!("{path}/{KNOWN}.rs"), "// by hand").unwrap();
    let error = run_raw(&url, metadata.clone(), &entities, &path, false).unwrap_err();
    assert_eq!(error.to_string(), tf(key::APPLIED_UNKNOWN, &[OTHER]));

    // Both named: the command goes on.
    fs::write(
        format!("{path}/lib.rs"),
        format!("mod {OTHER};\nmod {KNOWN};\n{}", initial_lib()),
    )
    .unwrap();
    fs::write(format!("{path}/{OTHER}.rs"), "// by hand").unwrap();
    let outcome = run_raw(&url, metadata, &entities, &path, false);
    record(&[]);
    outcome.unwrap();
    assert_eq!(generated(&path).len(), 3);
}
on_every_engine!(a_migration_the_database_knows_and_lib_does_not_is_refused);
