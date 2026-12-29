//! The plans, schemas and folders the tests of the commands share.
use std::fs;

use super::{
    super::*,
    test_engines::{TestEngine, run_on},
};
use crate::migration::{
    tests::write_manifest,
    types::{ParsedColumn, ParsedFk},
};

pub(super) fn temp(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rq_mk_{tag}_{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    // A folder of migrations is a crate `runique new` wrote: the master
    // refuses one without its manifest.
    if tag.contains("mig") {
        write_manifest(&dir);
    }
    dir
}

/// The manifest of the migration crate in `dir`, as the master looks for it.
/// How many entries `folder` holds beside its manifest.
pub(super) fn files_beside_manifest(folder: &std::path::Path) -> usize {
    fs::read_dir(folder)
        .unwrap()
        .filter(|entry| entry.as_ref().unwrap().file_name() != "Cargo.toml")
        .count()
}

pub(super) fn schema(table: &str, fks: &[&str]) -> ParsedSchema {
    ParsedSchema {
        table_name: table.to_string(),
        primary_key: Some(ParsedColumn {
            name: "id".into(),
            col_type: crate::migration::ColumnType::Integer,
            ..ParsedColumn::default()
        }),
        key_columns: vec![],
        columns: vec![ParsedColumn {
            name: "title".into(),
            col_type: crate::migration::ColumnType::String,
            max_length: Some(50),
            ..ParsedColumn::default()
        }],
        foreign_keys: fks
            .iter()
            .map(|to| ParsedFk {
                from_column: format!("{to}_id"),
                to_table: (*to).to_string(),
                to_column: "id".into(),
                more_columns: Vec::new(),
                on_delete: crate::migration::FkAction::Cascade,
                on_update: crate::migration::FkAction::NoAction,
                name: None,
            })
            .collect(),
        indexes: vec![],
        extensions: Vec::new(),
    }
}

/// What the variants answer when every column of `tables` is new to them.
pub(super) fn columns_added(tables: &[&ParsedSchema]) -> Diff {
    let found = tables
        .iter()
        .flat_map(|schema| {
            schema.columns.iter().map(move |column| {
                Create::Column(CreateColumn {
                    table: schema.table_name.clone(),
                    column: column.clone(),
                })
            })
        })
        .collect();
    Diff {
        create: CreateAnswer(CreateFound(found).treat().0),
        ..Diff::default()
    }
}

/// No model of the project's own yet: the framework's migrations still
/// land in the `lib.rs` that `sea-orm-cli migrate init` wrote, its
/// placeholder gone; otherwise `migrate up` doesn't even compile.
pub(super) fn without_any_model_the_framework_migrations_are_wired_in(engine: &TestEngine) {
    let (entities, migrations) = (temp("ent_none"), temp("mig_none"));
    let (e, m) = (entities.to_str().unwrap(), migrations.to_str().unwrap());
    fs::write(
        migrations.join("lib.rs"),
        "pub use sea_orm_migration::prelude::*;\n\nmod m20220101_000001_create_table;\n\n\
         pub struct Migrator;\n\n#[async_trait::async_trait]\nimpl MigratorTrait for Migrator {\n    \
         fn migrations() -> Vec<Box<dyn MigrationTrait>> {\n        \
         vec![Box::new(m20220101_000001_create_table::Migration)]\n    }\n}\n",
    )
    .unwrap();
    fs::write(
        migrations.join("m20220101_000001_create_table.rs"),
        "// placeholder",
    )
    .unwrap();

    run_on(e, m, false, engine).unwrap();
    let lib = fs::read_to_string(migrations.join("lib.rs")).unwrap();
    let placeholder_file = migrations.join("m20220101_000001_create_table.rs").exists();
    let _ = (
        fs::remove_dir_all(&entities),
        fs::remove_dir_all(&migrations),
    );

    assert!(
        lib.contains("migrations_table::EihwazUsersMigration"),
        "{lib}"
    );
    // `AdminTableMigration` no longer creates the history: its own
    // migration must be there, or a new database has no history table.
    assert!(
        lib.contains("migrations_table::EihwazHistoryMigration"),
        "{lib}"
    );
    assert!(!lib.contains("m20220101_000001_create_table"), "{lib}");
    assert!(!placeholder_file);
}

/// The migrations a run on `state` writes for a database that keeps its
/// enums as `storage`: the name of each module and its content.
pub(crate) fn files_of(state: &ReadState, storage: EnumStorage) -> Result<Vec<(String, String)>> {
    let diff = answers_of(state, storage)?;
    let sorted = SortOrder::of(state, &diff);
    Ok(run_files("20260101_000000", &diff, &sorted, storage)
        .into_iter()
        .map(|(changes, module)| (module, changes.content(storage)))
        .collect())
}

/// The files of a run on `sorted` and `diff` as the build writes them under
/// `migrations_path`: named with the date the tests of the plans use, each
/// tagged as waiting and starting from the last migration of
/// `starting_points` about the same thing.
pub(super) fn built(
    diff: &Diff,
    sorted: &SortOrder,
    migrations_path: &str,
    starting_points: &[String],
) -> Plan {
    written_from(
        run_files("20260101_000000", diff, sorted, EnumStorage::Database),
        migrations_path,
        starting_points,
    )
}

/// The plan written from the files `listed`, each starting where
/// `starting_points` leave it.
pub(super) fn written_from(
    listed: Vec<(FileChanges, String)>,
    migrations_path: &str,
    starting_points: &[String],
) -> Plan {
    written(
        &from_point(listed, starting_points),
        migrations_path,
        EnumStorage::Database,
    )
}
