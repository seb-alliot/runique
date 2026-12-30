//! The migrations of each case under MySQL, stopped after each of their
//! statements: the tables are given back as they were.
use std::sync::{Arc, Mutex};

use runique_i18n::{Lang, keys::cli::migrate::error, t, tf, with_lang};
use sea_orm::{DbErr, Statement};
use sea_orm_migration::{MigrationName, MigratorTrait, MigratorTraitSelf};
use sea_query::{Alias, ColumnDef, Table};

use super::*;
use crate::{
    migration::{
        builder_rollback::mysql::{Told, read_tables, undone},
        runtime::RuniqueMigrator,
    },
    table_runique::eihwaz_migration::EihwazMigrationMigration,
};

/// The statements `migrations` run on `db`, the ones that only read left out.
async fn statements_of(
    db: &DatabaseConnection,
    migrations: &[Box<dyn MigrationTrait>],
    direction: Direction,
) -> Vec<Statement> {
    let ran = Arc::new(Mutex::new(Vec::new()));
    let mut listened = db.clone();
    let kept = Arc::clone(&ran);
    listened.set_metric_callback(move |info| {
        if !info.statement.sql.starts_with("SELECT") {
            kept.lock().unwrap().push(info.statement.clone());
        }
    });
    run(&listened, migrations, direction).await.unwrap();
    let statements = ran.lock().unwrap().clone();
    assert!(!statements.is_empty());
    statements
}

async fn stopped_after_each(name: &str, db: &DatabaseConnection, statements: &[Statement]) {
    // Each turn ends on the tables it started from.
    let before = read_tables(db, None).await.unwrap();
    for count in 1..=statements.len() {
        let ran = &statements[..count];
        for statement in ran {
            db.execute_raw(statement.clone())
                .await
                .unwrap_or_else(|e| panic!("{name}, {count}: {statement}: {e}"));
        }
        let sql: Vec<String> = ran.iter().map(|statement| statement.sql.clone()).collect();
        match undone(db, &before, &sql).await {
            Told::Nothing => {}
            Told::Undone {
                different, failed, ..
            } => {
                if !different.is_empty() || !failed.is_empty() {
                    let after = read_tables(db, None).await.unwrap();
                    let changed: Vec<_> = different
                        .iter()
                        .map(|table| (before.get(table), after.get(table)))
                        .collect();
                    panic!("{name}, {count}: {changed:#?}\n{failed:#?}\n{sql:#?}");
                }
            }
            other => panic!("{name}, {count}: {other:?}"),
        }
    }
}

pub(super) async fn check(name: &str) {
    let case = CASES.iter().find(|case| case.name == name).unwrap();
    if !case.engines.contains(&Engine::Mysql) {
        return;
    }
    let migrations = generated::migrations(name, false).unwrap();
    let Some(tried) = Empty::create(Engine::Mysql, &format!("{name}_halfway")).await else {
        return;
    };
    // The statements are read on a database of their own: those tried start
    // from the rows of the case.
    let model = Empty::create(Engine::Mysql, &format!("{name}_whole"))
        .await
        .unwrap();
    for db in [&tried.db, &model.db] {
        run(db, &migrations.before, Direction::Up).await.unwrap();
        write_rows(db, case.rows).await;
    }
    let up = statements_of(&model.db, &migrations.after, Direction::Up).await;
    write_rows(&model.db, case.used).await;
    let down = with_given_values(
        case.given(),
        statements_of(&model.db, &migrations.after, Direction::Down),
    )
    .await;
    stopped_after_each(name, &tried.db, &up).await;

    run(&tried.db, &migrations.after, Direction::Up)
        .await
        .unwrap();
    stopped_after_each(name, &tried.db, &down).await;

    tried.remove().await;
    model.remove().await;
}

/// What the second migration of the launch does before it fails.
#[derive(Clone, Copy)]
enum Second {
    /// It changes the table of the first, and creates one.
    Followed,
    /// It runs a statement Runique doesn't know.
    Unknown,
    /// It runs one Runique doesn't see.
    Unseen,
}

struct First;
struct Then(Second);

impl MigrationName for First {
    fn name(&self) -> &str {
        "m1"
    }
}

impl MigrationName for Then {
    fn name(&self) -> &str {
        "m2"
    }
}

fn books(name: &str) -> sea_query::TableCreateStatement {
    Table::create()
        .table(Alias::new(name))
        .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
        .col(ColumnDef::new(Alias::new("title")).string().not_null())
        .to_owned()
}

#[sea_orm_migration::async_trait::async_trait]
impl MigrationTrait for First {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.create_table(books("books")).await
    }
}

#[sea_orm_migration::async_trait::async_trait]
impl MigrationTrait for Then {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        manager.create_table(books("novels")).await?;
        match self.0 {
            Second::Followed => {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new("books"))
                            .drop_column(Alias::new("title"))
                            .to_owned(),
                    )
                    .await?;
            }
            Second::Unknown => {
                db.execute_raw(Statement::from_string(DbBackend::MySql, VIEW))
                    .await?;
            }
            Second::Unseen => {
                db.execute_unprepared("CREATE TABLE unseen (id int)")
                    .await?;
            }
        }
        manager.create_table(books("books")).await
    }
}

const VIEW: &str = "CREATE VIEW titles AS SELECT title FROM books";

macro_rules! project {
    ($name:ident, $second:expr) => {
        struct $name;

        impl MigratorTrait for $name {
            fn migrations() -> Vec<Box<dyn MigrationTrait>> {
                vec![
                    Box::new(EihwazMigrationMigration),
                    Box::new(First),
                    Box::new(Then($second)),
                ]
            }
        }
    };
}
project!(Followed, Second::Followed);
project!(Unknown, Second::Unknown);
project!(Unseen, Second::Unseen);

/// Launches the migrations of `M`: the error, then the tables that are left.
async fn launched<M: MigratorTrait + Send + Sync>(
    name: &str,
    migrator: M,
) -> Option<(String, Vec<String>, Vec<String>)> {
    let tried = Empty::create(Engine::Mysql, name).await?;
    // The messages are compared in English, whatever the system's language.
    let refused = with_lang(Lang::En, RuniqueMigrator(migrator).up(&tried.db, None))
        .await
        .unwrap_err()
        .to_string();
    let applied = M::get_applied_migrations(&tried.db)
        .await
        .unwrap()
        .iter()
        .map(|migration| migration.name().to_string())
        .collect();
    let tables = read_tables(&tried.db, None).await.unwrap();
    let columns = tables
        .iter()
        .filter(|(table, _)| !table.contains("migration"))
        .flat_map(|(table, definition)| {
            definition
                .columns
                .iter()
                .map(move |(column, _)| format!("{table}.{column}"))
        })
        .collect();
    tried.remove().await;
    Some((refused, columns, applied))
}

#[tokio::test]
async fn a_launch_undoes_the_migration_that_fails_and_keeps_the_others() {
    let Some((refused, columns, applied)) = launched("launch_followed", Followed).await else {
        return;
    };
    assert!(refused.contains("books"), "{refused}");
    assert!(refused.contains(&*t(error::MYSQL_UNDONE)), "{refused}");
    assert!(
        refused.ends_with(&tf(error::MYSQL_ROWS_NOT_BACK, &["books.title"])),
        "{refused}"
    );
    assert_eq!(columns, ["books.id", "books.title"]);
    assert_eq!(applied.last().unwrap(), "m1");
}

#[tokio::test]
async fn a_statement_that_can_not_be_followed_leaves_everything_as_it_is() {
    let Some((refused, columns, _)) = launched("launch_unknown", Unknown).await else {
        return;
    };
    assert!(
        refused.ends_with(&tf(error::MYSQL_NOT_UNDONE, &[VIEW])),
        "{refused}"
    );
    let all = ["books.id", "books.title", "novels.id", "novels.title"];
    assert_eq!(columns, all);

    let (refused, columns, _) = launched("launch_unseen", Unseen).await.unwrap();
    assert!(refused.ends_with(&*t(error::MYSQL_NOT_SEEN)), "{refused}");
    assert_eq!(columns, [&all[..], &["unseen.id"]].concat());
}
