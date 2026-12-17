//! `merge_enum_value` on each engine: what is checked is what the rows hold
//! and, under PostgreSQL, what the type and the defaults have become.
//! PostgreSQL and MySQL are the servers `.env.test` names; without its
//! address the test is skipped, as the other tests on a server are.
use sea_orm::{ConnectionTrait, Database, DatabaseConnection, DbBackend};
use sea_orm_migration::SchemaManager;
use sea_query::{
    Alias, ColumnDef, ColumnType, Expr, ExprTrait, Index, IntoIden, Order, Query, Table,
    TableCreateStatement, extension::postgres::Type,
};

use super::execute;

/// The connection to the server `variable` names, SQLite in memory for an
/// empty one; `None` when the variable is not set.
async fn connect(variable: &str) -> Option<DatabaseConnection> {
    let url = if variable.is_empty() {
        "sqlite::memory:".to_string()
    } else {
        let _ = dotenvy::from_filename("../.env.test");
        let Ok(url) = std::env::var(variable) else {
            eprintln!("skipped: {variable} is not set");
            return None;
        };
        url
    };
    Some(
        Database::connect(&url)
            .await
            .unwrap_or_else(|e| panic!("{variable} is set but its database is unreachable: {e}")),
    )
}

/// What a test works on: an enum and tables of its own, so that tests on one
/// server never meet.
struct Project {
    db: DatabaseConnection,
    name: String,
}

impl Project {
    /// The enum `rq_merge_<tag>` with `values`, a type under PostgreSQL only.
    async fn with(variable: &str, tag: &str, values: &[&str]) -> Option<Self> {
        let project = Self {
            db: connect(variable).await?,
            name: format!("rq_merge_{tag}"),
        };
        project.remove().await;
        if project.is_postgres() {
            SchemaManager::new(&project.db)
                .create_type(
                    Type::create()
                        .as_enum(Alias::new(&project.name))
                        .values(values.iter().map(|value| Alias::new(*value)))
                        .to_owned(),
                )
                .await
                .unwrap();
        }
        Some(project)
    }

    fn is_postgres(&self) -> bool {
        self.db.get_database_backend() == DbBackend::Postgres
    }

    fn table(&self, of: &str) -> String {
        format!("{}_{of}", self.name)
    }

    async fn remove(&self) {
        for of in ["books", "movies", "genres", "notes"] {
            self.db
                .execute(
                    &Table::drop()
                        .table(Alias::new(self.table(of)))
                        .if_exists()
                        .to_owned(),
                )
                .await
                .unwrap();
        }
        if self.is_postgres() {
            for name in [self.name.clone(), format!("{}_former", self.name)] {
                SchemaManager::new(&self.db)
                    .drop_type(Type::drop().if_exists().name(Alias::new(name)).to_owned())
                    .await
                    .unwrap();
            }
        }
    }

    /// A column of the enum: its type under PostgreSQL, text elsewhere.
    fn enum_column(&self, column: &str) -> ColumnDef {
        let of = if self.is_postgres() {
            ColumnType::Enum {
                name: Alias::new(&self.name).into_iden(),
                variants: Vec::new(),
            }
        } else {
            ColumnType::String(Default::default())
        };
        ColumnDef::new_with_type(Alias::new(column), of)
    }

    /// A table with an `id`, the `others` as integers, and the enum in
    /// `column`.
    fn definition(&self, of: &str, others: &[&str], column: ColumnDef) -> TableCreateStatement {
        let mut table = Table::create();
        table
            .table(Alias::new(self.table(of)))
            .col(ColumnDef::new(Alias::new("id")).integer().primary_key());
        for other in others {
            table.col(ColumnDef::new(Alias::new(*other)).integer());
        }
        table.col(column);
        table
    }

    /// Writes a row: its `id`, the enum in `column`, and `others`.
    async fn insert(
        &self,
        of: &str,
        id: i32,
        (column, value): (&str, &str),
        others: &[(&str, i32)],
    ) {
        let mut columns = vec![Alias::new("id"), Alias::new(column)];
        let mut values: Vec<Expr> =
            vec![id.into(), Expr::val(value).as_enum(Alias::new(&self.name))];
        for (other, number) in others {
            columns.push(Alias::new(*other));
            values.push((*number).into());
        }
        self.db
            .execute(
                &Query::insert()
                    .into_table(Alias::new(self.table(of)))
                    .columns(columns)
                    .values_panic(values)
                    .to_owned(),
            )
            .await
            .unwrap();
    }

    /// The rows of a table, by `id`, with what `column` holds.
    async fn rows(&self, of: &str, column: &str) -> Vec<(i32, String)> {
        let held = Expr::col(Alias::new(column));
        let held = if self.is_postgres() {
            held.cast_as(Alias::new("text"))
        } else {
            held
        };
        self.db
            .query_all(
                &Query::select()
                    .column(Alias::new("id"))
                    .expr(held)
                    .from(Alias::new(self.table(of)))
                    .order_by(Alias::new("id"), Order::Asc)
                    .to_owned(),
            )
            .await
            .unwrap()
            .iter()
            .map(|row| {
                (
                    row.try_get_by_index(0).unwrap(),
                    row.try_get_by_index(1).unwrap(),
                )
            })
            .collect()
    }

    /// Merges `from` into `to` with `places`, a table and its column.
    async fn merge(&self, from: &str, to: &str, places: &[(&str, &str)]) {
        let tables: Vec<(String, &str)> = places
            .iter()
            .map(|(of, column)| (self.table(of), *column))
            .collect();
        let places: Vec<(&str, &str)> = tables
            .iter()
            .map(|(table, column)| (table.as_str(), *column))
            .collect();
        execute(&SchemaManager::new(&self.db), &self.name, from, to, &places)
            .await
            .unwrap();
    }
}

fn held(rows: &[(i32, &str)]) -> Vec<(i32, String)> {
    rows.iter()
        .map(|(id, value)| (*id, (*value).to_string()))
        .collect()
}

// The rows that hold the value take the other, in every place, and the
// others keep theirs. Once more, there is nothing left to do.
async fn the_rows_of_every_place_take_the_value(variable: &str, tag: &str) {
    let Some(project) = Project::with(variable, tag, &["Roman", "Poesie", "L'été"]).await else {
        return;
    };
    for of in ["books", "movies"] {
        project
            .db
            .execute(&project.definition(of, &[], project.enum_column("genre")))
            .await
            .unwrap();
        for (id, value) in [(1, "Roman"), (2, "Poesie"), (3, "L'été"), (4, "Poesie")] {
            project.insert(of, id, ("genre", value), &[]).await;
        }
    }

    for _ in 0..2 {
        project
            .merge(
                "Poesie",
                "Roman",
                &[("books", "genre"), ("movies", "genre")],
            )
            .await;
        for of in ["books", "movies"] {
            assert_eq!(
                project.rows(of, "genre").await,
                held(&[(1, "Roman"), (2, "Roman"), (3, "L'été"), (4, "Roman")]),
                "{of}"
            );
        }
    }
    project.remove().await;
}

// An owner that has both values in a list field keeps one row.
async fn an_owner_that_has_both_keeps_one(variable: &str, tag: &str) {
    let Some(project) = Project::with(variable, tag, &["Roman", "Poesie"]).await else {
        return;
    };
    let table = project.table("genres");
    project
        .db
        .execute(&project.definition("genres", &["owner_id"], project.enum_column("value")))
        .await
        .unwrap();
    project
        .db
        .execute(
            &Index::create()
                .name(format!("{table}_owner_id_value_uniq"))
                .table(Alias::new(&table))
                .col(Alias::new("owner_id"))
                .col(Alias::new("value"))
                .unique()
                .to_owned(),
        )
        .await
        .unwrap();
    for (id, owner, value) in [
        (1, 1, "Roman"),
        (2, 1, "Poesie"),
        (3, 2, "Poesie"),
        (4, 3, "Roman"),
    ] {
        project
            .insert("genres", id, ("value", value), &[("owner_id", owner)])
            .await;
    }

    project
        .merge("Poesie", "Roman", &[("genres", "value")])
        .await;

    assert_eq!(
        project.rows("genres", "value").await,
        held(&[(1, "Roman"), (3, "Roman"), (4, "Roman")])
    );
    project.remove().await;
}

// A table that only looks like the one of a list field, with a column more:
// none of its rows is taken away.
async fn a_table_with_another_column_loses_no_row(variable: &str, tag: &str) {
    let Some(project) = Project::with(variable, tag, &["Roman", "Poesie"]).await else {
        return;
    };
    project
        .db
        .execute(&project.definition(
            "notes",
            &["owner_id", "pages"],
            project.enum_column("value"),
        ))
        .await
        .unwrap();
    for (id, value) in [(1, "Roman"), (2, "Poesie")] {
        project
            .insert(
                "notes",
                id,
                ("value", value),
                &[("owner_id", 1), ("pages", id)],
            )
            .await;
    }

    project
        .merge("Poesie", "Roman", &[("notes", "value")])
        .await;

    assert_eq!(
        project.rows("notes", "value").await,
        held(&[(1, "Roman"), (2, "Roman")])
    );
    project.remove().await;
}

macro_rules! on_engine {
    ($module:ident, $feature:literal, $variable:literal) => {
        #[cfg(feature = $feature)]
        mod $module {
            #[tokio::test]
            async fn the_rows_of_every_place_take_the_value() {
                super::the_rows_of_every_place_take_the_value($variable, "rows").await;
            }

            #[tokio::test]
            async fn an_owner_that_has_both_keeps_one() {
                super::an_owner_that_has_both_keeps_one($variable, "both").await;
            }

            #[tokio::test]
            async fn a_table_with_another_column_loses_no_row() {
                super::a_table_with_another_column_loses_no_row($variable, "other").await;
            }
        }
    };
}

on_engine!(sqlite, "sqlite", "");
on_engine!(postgres, "postgres", "DATABASE_URL_PG");
on_engine!(mysql, "mysql", "DATABASE_URL_MYSQL");

// PostgreSQL: the type has the value no more and keeps the order of the
// others; a default stays, or becomes the value that replaces it; a column
// without a default has none; `NOT NULL` stays. No former type is left.
#[cfg(feature = "postgres")]
#[tokio::test]
async fn under_postgres_the_type_loses_the_value_and_the_defaults_stay() {
    use crate::migration::data::enum_value::replace_type::values_of;

    let values = ["Roman", "Poesie", "L'été", "Essai"];
    let Some(project) = Project::with("DATABASE_URL_PG", "type", &values).await else {
        return;
    };
    for (of, default) in [
        ("books", Some("L'été")),
        ("movies", Some("Poesie")),
        ("notes", None),
    ] {
        let mut column = project.enum_column("genre");
        if let Some(value) = default {
            column.not_null().default(value);
        }
        project
            .db
            .execute(&project.definition(of, &[], column))
            .await
            .unwrap();
    }

    project.merge("Poesie", "Roman", &[]).await;

    let manager = SchemaManager::new(&project.db);
    let left = values_of(&manager, &project.name).await.unwrap();
    assert_eq!(left, ["Roman", "L'été", "Essai"]);
    let former = format!("{}_former", project.name);
    assert!(values_of(&manager, &former).await.unwrap().is_empty());
    for (of, expected) in [
        ("books", Some("L'été")),
        ("movies", Some("Roman")),
        ("notes", None),
    ] {
        project
            .db
            .execute(
                &Query::insert()
                    .into_table(Alias::new(project.table(of)))
                    .columns([Alias::new("id")])
                    .values_panic([1i32.into()])
                    .to_owned(),
            )
            .await
            .unwrap();
        let row = project
            .db
            .query_one(
                &Query::select()
                    .expr(Expr::col(Alias::new("genre")).cast_as(Alias::new("text")))
                    .from(Alias::new(project.table(of)))
                    .to_owned(),
            )
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            row.try_get_by_index::<Option<String>>(0)
                .unwrap()
                .as_deref(),
            expected,
            "{of}"
        );
    }
    let empty = project
        .db
        .execute(
            &Query::insert()
                .into_table(Alias::new(project.table("books")))
                .columns([Alias::new("id"), Alias::new("genre")])
                .values_panic([
                    2i32.into(),
                    Expr::val(Option::<String>::None).as_enum(Alias::new(&project.name)),
                ])
                .to_owned(),
        )
        .await;
    assert!(empty.is_err(), "the column is still required");
    project.remove().await;
}
