//! Nullable columns that become required in a table whose rows have no value
//! there: those rows take the value the developer gave, or the default of
//! the column, and the others keep theirs.
//!
//! The migration run here, `generated/make_required.rs`, is the text the
//! generator writes for these columns: the first test compares them.
//!
//! Postgres/MySQL need `docker compose -f docker-compose.yml up -d` and their
//! URL in `.env.test`; without it, those tests return early.

use runique::sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, DbErr, prelude::Date};
use runique_cli::migration::{
    ColumnType, Diff,
    types::{Fill, ParsedColumn},
};
use sea_orm_migration::{MigrationTrait, SchemaManager};
use sea_query::{
    Alias, ColumnDef, Expr, ExprTrait, Order, Query, Table, extension::postgres::Type,
};
use serial_test::serial;

use super::{alter_file, updated_column, updated_of};
use crate::helpers::{db, db_mysql, db_postgres};

// As the generator lays it out: the comparison reads its text.
#[rustfmt::skip]
#[path = "generated/make_required.rs"]
mod make_required;

const TABLE: &str = "rq_null_books";
const MOOD: &str = "rq_null_mood";

/// Each column as it is, then as it becomes.
fn changes() -> Vec<(ParsedColumn, ParsedColumn)> {
    [
        ParsedColumn {
            name: "pages".into(),
            col_type: ColumnType::Integer,
            fill: Some(Fill::Given("Expr::val(7i64)".into())),
            ..ParsedColumn::default()
        },
        ParsedColumn {
            name: "day".into(),
            col_type: ColumnType::Date,
            default_value: Some("\"2026-01-31\"".into()),
            ..ParsedColumn::default()
        },
        ParsedColumn {
            name: "mood".into(),
            enum_name: Some(MOOD.into()),
            enum_string_values: vec!["Happy".into(), "Sad".into()],
            default_value: Some("\"Sad\"".into()),
            ..ParsedColumn::default()
        },
    ]
    .into_iter()
    .map(|to| {
        let from = ParsedColumn {
            nullable: true,
            fill: None,
            ..to.clone()
        };
        (from, to)
    })
    .collect()
}

#[test]
fn the_migration_run_here_is_the_one_the_generator_writes() {
    let diff = Diff {
        update: updated_of(
            changes()
                .into_iter()
                .map(|(from, to)| updated_column(TABLE, from, to))
                .collect(),
        ),
        ..Diff::default()
    };
    let lines = |text: &str| -> Vec<String> {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect()
    };
    assert_eq!(
        lines(&alter_file(TABLE, &diff)),
        lines(include_str!("generated/make_required.rs"))
    );
}

fn is_postgres(db: &DatabaseConnection) -> bool {
    db.get_database_backend() == DbBackend::Postgres
}

async fn clean(db: &DatabaseConnection) {
    db.execute(
        &Table::drop()
            .table(Alias::new(TABLE))
            .if_exists()
            .to_owned(),
    )
    .await
    .expect("drop the test table");
    if is_postgres(db) {
        db.execute(&Type::drop().if_exists().name(Alias::new(MOOD)).to_owned())
            .await
            .expect("drop the test type");
    }
}

/// The table with its three nullable columns.
async fn nullable_table(db: &DatabaseConnection) {
    let mut mood = ColumnDef::new(Alias::new("mood"));
    if is_postgres(db) {
        db.execute(
            &Type::create()
                .as_enum(Alias::new(MOOD))
                .values([Alias::new("Happy"), Alias::new("Sad")])
                .to_owned(),
        )
        .await
        .expect("create the test type");
        mood.custom(Alias::new(MOOD));
    } else {
        mood.string();
    }
    db.execute(
        &Table::create()
            .table(Alias::new(TABLE))
            .col(
                ColumnDef::new(Alias::new("id"))
                    .integer()
                    .not_null()
                    .primary_key(),
            )
            .col(ColumnDef::new(Alias::new("pages")).integer().null())
            .col(ColumnDef::new(Alias::new("day")).date().null())
            .col(mood.null())
            .to_owned(),
    )
    .await
    .expect("create the test table");
}

/// A row with its id and the columns of `values`, the others left out.
async fn insert(db: &DatabaseConnection, id: i32, values: Vec<(&str, Expr)>) -> Result<(), DbErr> {
    let (mut names, mut row): (Vec<Alias>, Vec<Expr>) = (vec![Alias::new("id")], vec![id.into()]);
    for (name, value) in values {
        names.push(Alias::new(name));
        row.push(value);
    }
    db.execute(
        &Query::insert()
            .into_table(Alias::new(TABLE))
            .columns(names)
            .values_panic(row)
            .to_owned(),
    )
    .await
    .map(|_| ())
}

/// Every row, by its id.
async fn rows(db: &DatabaseConnection) -> Vec<(i32, i32, String, String)> {
    let mood = Expr::col(Alias::new("mood"));
    let mood = if is_postgres(db) {
        mood.cast_as(Alias::new("text"))
    } else {
        mood
    };
    db.query_all(
        &Query::select()
            .columns(["id", "pages", "day"].map(Alias::new))
            .expr_as(mood, Alias::new("mood"))
            .from(Alias::new(TABLE))
            .order_by(Alias::new("id"), Order::Asc)
            .to_owned(),
    )
    .await
    .expect("read the rows")
    .iter()
    .map(|row| {
        (
            row.try_get("", "id").unwrap(),
            row.try_get("", "pages").unwrap(),
            row.try_get::<Date>("", "day").unwrap().to_string(),
            row.try_get("", "mood").unwrap(),
        )
    })
    .collect()
}

async fn the_empty_rows_are_filled_and_the_others_kept(db: &DatabaseConnection) {
    clean(db).await;
    nullable_table(db).await;
    insert(
        db,
        1,
        vec![
            ("pages", Expr::val(3)),
            ("day", Expr::val("2026-02-01".parse::<Date>().unwrap())),
            ("mood", Expr::val("Happy").as_enum(Alias::new(MOOD))),
        ],
    )
    .await
    .expect("a whole row");
    insert(db, 2, Vec::new()).await.expect("an empty row");
    let manager = SchemaManager::new(db);

    make_required::Migration
        .up(&manager)
        .await
        .expect("make the columns required in a table with rows");

    let whole = (1, 3, "2026-02-01".to_string(), "Happy".to_string());
    let filled = (2, 7, "2026-01-31".to_string(), "Sad".to_string());
    assert_eq!(rows(db).await, [whole.clone(), filled.clone()]);

    // `pages` is required, and the value given is no default; the two others
    // have theirs.
    assert!(
        insert(db, 3, Vec::new()).await.is_err(),
        "a row without `pages` was taken"
    );
    insert(db, 3, vec![("pages", Expr::val(1))])
        .await
        .expect("the defaults are used");

    // The way back takes nothing from the rows, and `NULL` is taken again.
    make_required::Migration
        .down(&manager)
        .await
        .expect("make the columns nullable again");
    let third = (3, 1, "2026-01-31".to_string(), "Sad".to_string());
    assert_eq!(rows(db).await, [whole, filled, third]);
    insert(db, 4, Vec::new())
        .await
        .expect("a row without `pages`");
    clean(db).await;
}

// The foreign keys are off, as `migration up` sets them: SQLite rebuilds a
// table with rows only then.
#[tokio::test]
async fn sqlite_fills_the_empty_rows_of_a_column_made_required() {
    let db = db::fresh_db().await;
    db::exec(&db, "PRAGMA foreign_keys = OFF").await;
    the_empty_rows_are_filled_and_the_others_kept(&db).await;
}

#[tokio::test]
#[serial]
async fn postgres_fills_the_empty_rows_of_a_column_made_required() {
    let Some(db) = db_postgres::connect().await else {
        return;
    };
    the_empty_rows_are_filled_and_the_others_kept(&db).await;
}

#[tokio::test]
#[serial]
async fn mysql_fills_the_empty_rows_of_a_column_made_required() {
    let Some(db) = db_mysql::connect().await else {
        return;
    };
    the_empty_rows_are_filled_and_the_others_kept(&db).await;
}
