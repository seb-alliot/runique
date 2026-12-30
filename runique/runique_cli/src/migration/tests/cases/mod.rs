//! Each case of `makemigrations`, from the models to the database. The
//! migrations are written by the command's own steps into `generated/`,
//! compiled with the tests, then run on each engine: `up`, `down`, `up`.
//! After an `up`, the database holds what the models declare, as if it had
//! been created from them; after a `down`, what it held before.
//!
//! When what the command writes changes, `generated/` is written again with
//! `cargo test --lib write_the_migrations_of_every_case -- --ignored`.
mod engines;
mod generated;
mod list;
mod rolled_back;
mod stopped_halfway;
mod structure;
mod written;

use std::{fs, path::Path};

use engines::{Empty, Engine};
use list::CASES;
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, TransactionTrait};
use sea_orm_migration::{MigrationTrait, SchemaManager};
use structure::{read, structure};
use written::{list as listed, written};

use super::*;
use crate::migration::utils::{
    Direction,
    database::mysql_indexes::take_back_lent_indexes,
    given_values::{GivenValue, with_given_values},
};

/// The module of an entity, and its `model!{}`.
type Model = (&'static str, &'static str);

/// A request, and what it gives: one text per row.
type Answer = (&'static str, &'static [&'static str]);

/// A value typed for `down`.
enum Typed {
    /// For the empty rows of a column: its table, its name, its type with the
    /// enum it has, the value.
    Column(
        &'static str,
        &'static str,
        (ColumnType, Option<&'static str>),
        &'static str,
    ),
    /// For the rows on a value that leaves: its enum, the value that leaves,
    /// the value they take.
    EnumRows(&'static str, &'static str, &'static str),
}

/// Models as they were migrated, then as they are now.
struct Case {
    name: &'static str,
    before: &'static [Model],
    after: &'static [Model],
    /// The values the developer gives, as (table, column, Rust).
    fill: &'static [(&'static str, &'static str, &'static str)],
    /// What is written in the tables before they change.
    rows: &'static [&'static str],
    /// What is written in the tables once changed, before `down`.
    used: &'static [&'static str],
    /// What `down` is given for the rows that have no value to go back to.
    typed: &'static [Typed],
    /// What the rows hold once changed, then once the change is undone.
    changed: &'static [Answer],
    undone: &'static [Answer],
    /// The engines that have what the models ask for.
    engines: &'static [Engine],
}

impl Case {
    const EMPTY: Self = Self {
        name: "",
        before: &[],
        after: &[],
        fill: &[],
        rows: &[],
        used: &[],
        typed: &[],
        changed: &[],
        undone: &[],
        engines: &[Engine::Postgres, Engine::Mysql, Engine::Sqlite],
    };

    /// The values of `typed`, for the migrations of the case: all in one
    /// file, they all have its name.
    fn given(&self) -> Vec<GivenValue> {
        self.typed
            .iter()
            .map(|typed| match typed {
                Typed::Column(table, column, kind, value) => {
                    GivenValue::to_column(self.name, table, column, *kind, value)
                }
                Typed::EnumRows(name, leaving, value) => {
                    GivenValue::to_enum_rows(self.name, name, leaving, value)
                }
            })
            .collect()
    }
}

/// The migrations of a case: those of the former models, the change, and
/// those of the models as they are now on an empty database.
pub(super) struct Migrations {
    before: Vec<Box<dyn MigrationTrait>>,
    after: Vec<Box<dyn MigrationTrait>>,
    expected: Vec<Box<dyn MigrationTrait>>,
}

fn folder() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/migration/tests/cases/generated")
}

#[test]
#[ignore = "writes the files of the tests"]
fn write_the_migrations_of_every_case() {
    for case in CASES {
        fs::write(folder().join(format!("{}.rs", case.name)), written(case)).unwrap();
    }
    fs::write(folder().join("mod.rs"), listed(CASES)).unwrap();
}

#[test]
fn the_migrations_run_here_are_the_ones_the_command_writes() {
    for case in CASES {
        let path = folder().join(format!("{}.rs", case.name));
        let kept = fs::read_to_string(&path).unwrap_or_default();
        assert!(
            kept == written(case),
            "{} is to be written again",
            case.name
        );
    }
}

/// Runs `migrations` as the launch does: in one transaction, which MySQL
/// doesn't keep to, the indexes lent to its keys taken back at the end.
async fn run(
    db: &DatabaseConnection,
    migrations: &[Box<dyn MigrationTrait>],
    direction: Direction,
) -> Result<(), sea_orm::DbErr> {
    let transaction = db.begin().await?;
    let manager = SchemaManager::new(&transaction);
    match direction {
        Direction::Up => {
            for migration in migrations {
                migration.up(&manager).await?;
            }
        }
        Direction::Down => {
            for migration in migrations.iter().rev() {
                migration.down(&manager).await?;
            }
        }
    }
    if db.get_database_backend() == DbBackend::MySql {
        take_back_lent_indexes(&manager).await?;
    }
    transaction.commit().await
}

/// Same lines, or the ones that differ.
fn same(step: &str, found: &[String], wanted: &[String]) {
    let only = |lines: &[String], others: &[String], sign: &str| -> String {
        lines
            .iter()
            .filter(|line| !others.contains(line))
            .map(|line| format!("\n  {sign} {line}"))
            .collect()
    };
    assert!(
        found == wanted,
        "{step}:{}{}",
        only(wanted, found, "missing"),
        only(found, wanted, "in excess")
    );
}

async fn holds(step: &str, db: &DatabaseConnection, answers: &[Answer]) {
    for (request, wanted) in answers {
        let found: Vec<String> = read::<1>(db, request)
            .await
            .into_iter()
            .map(|[v]| v)
            .collect();
        assert_eq!(found, *wanted, "{step}: {request}");
    }
}

async fn write_rows(db: &DatabaseConnection, rows: &[&str]) {
    for row in rows {
        db.execute_unprepared(row)
            .await
            .unwrap_or_else(|e| panic!("{row}: {e}"));
    }
}

async fn check(name: &str, engine: Engine) {
    let case = CASES.iter().find(|case| case.name == name).unwrap();
    if !case.engines.contains(&engine) {
        return;
    }
    let migrations = generated::migrations(name, engine == Engine::Postgres)
        .unwrap_or_else(|| panic!("{name} is to be written"));
    let Some(expected) = Empty::create(engine, &format!("{name}_x")).await else {
        return;
    };
    let tried = Empty::create(engine, name).await.unwrap();
    let db = &tried.db;
    let done = |step: &'static str| move |e: sea_orm::DbErr| panic!("{step}: {e}");

    run(&expected.db, &migrations.expected, Direction::Up)
        .await
        .unwrap_or_else(done("expected"));
    let models = structure(&expected.db).await;
    run(db, &migrations.before, Direction::Up)
        .await
        .unwrap_or_else(done("before"));
    write_rows(db, case.rows).await;
    let former = structure(db).await;

    for turn in ["first", "second"] {
        run(db, &migrations.after, Direction::Up)
            .await
            .unwrap_or_else(done("up"));
        same(&format!("{turn} up"), &structure(db).await, &models);
        if turn == "first" || case.used.is_empty() {
            holds("up", db, case.changed).await;
        }
        if turn == "first" {
            write_rows(db, case.used).await;
            with_given_values(case.given(), run(db, &migrations.after, Direction::Down))
                .await
                .unwrap_or_else(done("down"));
            same("down", &structure(db).await, &former);
            holds("down", db, case.undone).await;
        }
    }
    if engine == Engine::Sqlite {
        let broken = read::<1>(db, "SELECT \"table\" FROM pragma_foreign_key_check").await;
        assert!(broken.is_empty(), "keys without their row: {broken:?}");
    }
    with_given_values(case.given(), run(db, &migrations.after, Direction::Down))
        .await
        .unwrap_or_else(done("second down"));
    run(db, &migrations.before, Direction::Down)
        .await
        .unwrap_or_else(done("all down"));
    same("all down", &structure(db).await, &[]);

    expected.remove().await;
    tried.remove().await;
}

macro_rules! on_each_engine {
    ($($case:ident),* $(,)?) => {
        $(mod $case {
            use super::*;

            #[tokio::test]
            async fn postgres() {
                check(stringify!($case), Engine::Postgres).await;
            }

            #[tokio::test]
            async fn mysql() {
                check(stringify!($case), Engine::Mysql).await;
            }

            #[tokio::test]
            async fn mysql_stopped_halfway() {
                stopped_halfway::check(stringify!($case)).await;
            }

            #[tokio::test]
            async fn sqlite() {
                check(stringify!($case), Engine::Sqlite).await;
            }
        })*

        #[test]
        fn every_case_is_run() {
            let run = [$(stringify!($case)),*];
            let known: Vec<&str> = CASES.iter().map(|case| case.name).collect();
            assert_eq!(known, run);
        }
    };
}

on_each_engine!(
    unique_column_dropped,
    unique_column_added,
    column_renamed_in_its_indexes,
    named_index_redefined,
    column_renamed_in_its_named_index,
    column_renamed_and_redefined,
    column_dropped_with_its_index,
    columns_redefined,
    required_columns_added,
    columns_swapped,
    columns_shifted,
    unique_columns_swapped,
    columns_rotated,
    key_columns_swapped,
    tables_swapped,
    tables_shifted,
    tables_renamed,
    tables_rotated,
    tables_swapped_under_the_keys_of_another,
    tables_swapped_and_changed,
    table_renamed_with_a_key_to_a_new_table,
    key_dropped_as_its_target_is_renamed,
    table_dropped_as_its_target_is_renamed,
    key_added,
    key_dropped,
    key_action_changed,
    key_column_added,
    key_column_dropped,
    key_column_renamed,
    key_column_made_unique,
    column_retyped_as_it_takes_a_key,
    key_column_made_required,
    target_dropped,
    index_on_a_key_added,
    index_on_a_key_dropped,
    index_dropped_with_its_key,
    cycle_of_keys_created,
    cycle_of_keys_dropped,
    enum_default_renamed,
    enum_value_renamed_then_used,
    enum_value_merged,
    enum_value_added,
    required_columns_dropped,
    required_enum_column_dropped,
    columns_made_nullable,
    column_renamed_and_made_nullable,
    enum_renamed,
    enum_column_dropped,
    enum_column_left,
    enum_column_entered,
    enum_table_dropped,
    enum_column_moved_to_another,
    enum_column_moved_to_the_one_left,
    list_field_added,
    list_field_dropped,
    list_field_renamed,
    long_text_with_a_default,
    long_text_default_dropped,
    partial_index_added,
    partial_index_condition_changed,
    partial_index_column_renamed,
    partial_index_column_made_enum,
    partial_index_enum_value_added,
    partial_index_enum_value_renamed,
    partial_index_enum_value_merged,
    search_indexes_added,
    renamed_table_pointed_to_by_several_columns,
);
