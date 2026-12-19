//! Columns added to a table that has rows: required ones, whose value the
//! developer gave, one whose default is the current time and a unique one.
//!
//! The migration run here, `generated/add_columns.rs`, is the text the
//! generator writes for these columns: the first test compares them.
//!
//! Postgres/MySQL need `docker compose -f docker-compose.yml up -d` and their
//! URL in `.env.test`; without it, those tests return early.

use runique::sea_orm::{
    ConnectionTrait, DatabaseConnection, DbBackend, ExecResult,
    prelude::{Date, DateTime, Decimal, Json, Uuid},
};
use runique_cli::migration::{
    ColumnType, Diff,
    types::{Fill, ParsedColumn},
};
use sea_orm_migration::{MigrationTrait, SchemaManager};
use sea_query::{
    Alias, ColumnDef, Expr, ExprTrait, Order, Query, Table, extension::postgres::Type,
};
use serial_test::serial;

use super::{added_column, alter_file, created_of};
use crate::helpers::{db, db_mysql, db_postgres};

// As the generator lays it out: the comparison reads its text.
#[rustfmt::skip]
#[path = "generated/add_columns.rs"]
mod add_columns;

const TABLE: &str = "rq_req_books";
const MOOD: &str = "rq_req_mood";
const CODE: &str = "67e55044-10b1-426f-9247-bb680e5fe0c8";
const REQUIRED: [&str; 6] = ["pages", "price", "day", "code", "extras", "mood"];

fn filled(name: &str, col_type: ColumnType, value: &str) -> ParsedColumn {
    ParsedColumn {
        name: name.into(),
        col_type,
        fill: Some(Fill::Given(value.into())),
        ..ParsedColumn::default()
    }
}

fn parsed(name: &str, value: &str) -> String {
    format!(
        "Expr::val({value:?}.parse::<sea_orm::prelude::{name}>().map_err(|error| DbErr::Custom(error.to_string()))?)"
    )
}

fn columns() -> Vec<ParsedColumn> {
    vec![
        filled("pages", ColumnType::Integer, "Expr::val(7i64)"),
        ParsedColumn {
            decimal_len: Some((6, 2)),
            ..filled("price", ColumnType::Decimal, &parsed("Decimal", "12.5"))
        },
        filled("day", ColumnType::Date, &parsed("Date", "2026-01-31")),
        filled("code", ColumnType::Uuid, &parsed("Uuid", CODE)),
        filled("extras", ColumnType::Json, &parsed("Json", "[1,2]")),
        ParsedColumn {
            enum_name: Some(MOOD.into()),
            enum_string_values: vec!["Happy".into(), "Sad".into()],
            ..filled(
                "mood",
                ColumnType::String,
                r#"Expr::val("Sad").as_enum(Alias::new("rq_req_mood"))"#,
            )
        },
        ParsedColumn {
            name: "seen".into(),
            col_type: ColumnType::DateTime,
            has_default_now: true,
            ..ParsedColumn::default()
        },
        ParsedColumn {
            name: "tag".into(),
            max_length: Some(40),
            nullable: true,
            unique: true,
            ..ParsedColumn::default()
        },
    ]
}

#[test]
fn the_migration_run_here_is_the_one_the_generator_writes() {
    let diff = Diff {
        create: created_of(
            columns()
                .into_iter()
                .map(|column| added_column(TABLE, column))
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
        lines(include_str!("generated/add_columns.rs"))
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

/// The table with two rows, and the type its enum column will have.
async fn two_rows(db: &DatabaseConnection) {
    if is_postgres(db) {
        db.execute(
            &Type::create()
                .as_enum(Alias::new(MOOD))
                .values([Alias::new("Happy"), Alias::new("Sad")])
                .to_owned(),
        )
        .await
        .expect("create the test type");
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
            .to_owned(),
    )
    .await
    .expect("create the test table");
    for id in [1, 2] {
        db.execute(
            &Query::insert()
                .into_table(Alias::new(TABLE))
                .columns([Alias::new("id")])
                .values_panic([id.into()])
                .to_owned(),
        )
        .await
        .expect("insert a row");
    }
}

/// A row with every required column but `missing`.
async fn insert(
    db: &DatabaseConnection,
    id: i32,
    tag: &str,
    missing: &str,
) -> Result<ExecResult, runique::sea_orm::DbErr> {
    let mut columns = vec![Alias::new("id"), Alias::new("tag")];
    let mut values: Vec<Expr> = vec![id.into(), tag.into()];
    for (name, value) in REQUIRED.into_iter().zip([
        Expr::val(1),
        Expr::val(Decimal::new(150, 2)),
        Expr::val("2026-02-01".parse::<Date>().unwrap()),
        Expr::val(CODE.parse::<Uuid>().unwrap()),
        Expr::val("{}".parse::<Json>().unwrap()),
        Expr::val("Happy").as_enum(Alias::new(MOOD)),
    ]) {
        if name != missing {
            columns.push(Alias::new(name));
            values.push(value);
        }
    }
    db.execute(
        &Query::insert()
            .into_table(Alias::new(TABLE))
            .columns(columns)
            .values_panic(values)
            .to_owned(),
    )
    .await
}

async fn the_rows_are_filled_and_the_columns_required(db: &DatabaseConnection) {
    clean(db).await;
    two_rows(db).await;
    let manager = SchemaManager::new(db);

    add_columns::Migration
        .up(&manager)
        .await
        .expect("add the columns to a table with rows");

    let mood = Expr::col(Alias::new("mood"));
    let mood = if is_postgres(db) {
        mood.cast_as(Alias::new("text"))
    } else {
        mood
    };
    let rows = db
        .query_all(
            &Query::select()
                .columns(
                    [
                        "id", "pages", "price", "day", "code", "extras", "seen", "tag",
                    ]
                    .map(Alias::new),
                )
                .expr_as(mood, Alias::new("mood"))
                .from(Alias::new(TABLE))
                .order_by(Alias::new("id"), Order::Asc)
                .to_owned(),
        )
        .await
        .expect("read the rows");
    assert_eq!(rows.len(), 2);
    // Read in the types the entities have.
    for (row, id) in rows.iter().zip([1, 2]) {
        assert_eq!(row.try_get::<i32>("", "id").unwrap(), id);
        assert_eq!(row.try_get::<i32>("", "pages").unwrap(), 7);
        assert_eq!(
            row.try_get::<Decimal>("", "price").unwrap(),
            Decimal::new(125, 1)
        );
        assert_eq!(
            row.try_get::<Date>("", "day").unwrap().to_string(),
            "2026-01-31"
        );
        assert_eq!(row.try_get::<Uuid>("", "code").unwrap().to_string(), CODE);
        assert_eq!(
            row.try_get::<Json>("", "extras").unwrap().to_string(),
            "[1,2]"
        );
        assert_eq!(row.try_get::<String>("", "mood").unwrap(), "Sad");
        row.try_get::<DateTime>("", "seen").expect("a time");
        assert_eq!(row.try_get::<Option<String>>("", "tag").unwrap(), None);
    }

    // Required, and the value given is no default.
    for missing in REQUIRED {
        assert!(
            insert(db, 3, "a", missing).await.is_err(),
            "a row without `{missing}` was taken"
        );
    }
    // The current time is a default; the unique column takes a value once.
    insert(db, 3, "a", "").await.expect("a whole row");
    assert!(insert(db, 4, "a", "").await.is_err(), "`a` taken twice");
    insert(db, 4, "b", "").await.expect("another tag");
    clean(db).await;
}

// The foreign keys are off, as `migration up` sets them: SQLite rebuilds a
// table with rows only then.
#[tokio::test]
async fn sqlite_fills_the_rows_of_a_required_column() {
    let db = db::fresh_db().await;
    db::exec(&db, "PRAGMA foreign_keys = OFF").await;
    the_rows_are_filled_and_the_columns_required(&db).await;
}

#[tokio::test]
#[serial]
async fn postgres_fills_the_rows_of_a_required_column() {
    let Some(db) = db_postgres::connect().await else {
        return;
    };
    the_rows_are_filled_and_the_columns_required(&db).await;
}

#[tokio::test]
#[serial]
async fn mysql_fills_the_rows_of_a_required_column() {
    let Some(db) = db_mysql::connect().await else {
        return;
    };
    the_rows_are_filled_and_the_columns_required(&db).await;
}
