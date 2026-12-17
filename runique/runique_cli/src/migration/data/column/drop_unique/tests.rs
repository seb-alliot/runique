//! `drop_unique` on each engine: what is checked is the database, which takes
//! the same value twice or refuses it. PostgreSQL and MySQL are the servers
//! `.env.test` names; without its address the test is skipped, as the other
//! tests on a server are.
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, ColumnDef, Query, Table, TableCreateStatement};

use super::execute;

/// The connection to the server `variable` names, `None` without it.
#[cfg(any(feature = "postgres", feature = "mysql"))]
async fn connect(variable: &str) -> Option<DatabaseConnection> {
    let _ = dotenvy::from_filename("../.env.test");
    let Ok(url) = std::env::var(variable) else {
        eprintln!("skipped: {variable} is not set");
        return None;
    };
    Some(
        Database::connect(&url)
            .await
            .unwrap_or_else(|e| panic!("{variable} is set but its database is unreachable: {e}")),
    )
}

/// What a test works on: its own tables, so that tests on one server never
/// meet.
struct Tables {
    child: String,
    parent: String,
}

impl Tables {
    fn of(tag: &str) -> Self {
        Self {
            child: format!("rq_unique_{tag}"),
            parent: format!("rq_unique_{tag}_parent"),
        }
    }

    async fn remove(&self, db: &DatabaseConnection) {
        for name in [&self.child, &self.parent] {
            db.execute(&Table::drop().table(Alias::new(name)).if_exists().to_owned())
                .await
                .unwrap();
        }
    }

    /// `id`, `code` (unique or not) and `place`, all integers.
    fn definition(&self, unique: bool) -> TableCreateStatement {
        let mut code = ColumnDef::new(Alias::new("code"));
        code.integer().not_null();
        if unique {
            code.unique_key();
        }
        Table::create()
            .table(Alias::new(&self.child))
            .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
            .col(code)
            .col(ColumnDef::new(Alias::new("place")).integer().not_null())
            .to_owned()
    }

    async fn create(&self, db: &DatabaseConnection, unique: bool) {
        self.remove(db).await;
        db.execute(&self.definition(unique)).await.unwrap();
    }

    /// Whether two rows with the same `column` are taken, the other of
    /// `code` and `place` differing with `differs`; the rows are taken away
    /// again.
    async fn takes_twice(&self, db: &DatabaseConnection, column: &str, differs: bool) -> bool {
        let other = if column == "place" { "code" } else { "place" };
        let mut taken = true;
        for id in [1i32, 2] {
            taken &= db
                .execute(
                    &Query::insert()
                        .into_table(Alias::new(&self.child))
                        .columns([Alias::new("id"), Alias::new(column), Alias::new(other)])
                        .values_panic([
                            id.into(),
                            1i32.into(),
                            (if differs { id } else { 1 }).into(),
                        ])
                        .to_owned(),
                )
                .await
                .is_ok();
        }
        db.execute(
            &Query::delete()
                .from_table(Alias::new(&self.child))
                .to_owned(),
        )
        .await
        .unwrap();
        taken
    }
}

// Nothing is asked of SQLite, where the uniqueness goes with the table
// rebuilt: the column is still unique.
#[cfg(feature = "sqlite")]
#[tokio::test]
async fn nothing_is_done_under_sqlite() {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    let tables = Tables::of("sqlite");
    tables.create(&db, true).await;
    execute(&SchemaManager::new(&db), &tables.child, "code")
        .await
        .unwrap();
    assert!(!tables.takes_twice(&db, "code", true).await);
}

#[cfg(any(feature = "postgres", feature = "mysql"))]
mod cases {
    use sea_query::{ForeignKey, Index};

    use super::*;

    // A second constraint on the same column, as the migrations written
    // before left one: none is forgotten.
    pub(super) async fn every_constraint_on_the_column_goes(variable: &str, tag: &str) {
        let Some(db) = connect(variable).await else {
            return;
        };
        let tables = Tables::of(tag);
        tables.create(&db, true).await;
        db.execute(
            &Table::alter()
                .table(Alias::new(&tables.child))
                .modify_column(
                    ColumnDef::new(Alias::new("code"))
                        .integer()
                        .not_null()
                        .unique_key(),
                )
                .to_owned(),
        )
        .await
        .unwrap();
        assert!(!tables.takes_twice(&db, "code", true).await, "unique");

        let manager = SchemaManager::new(&db);
        execute(&manager, &tables.child, "code").await.unwrap();
        assert!(tables.takes_twice(&db, "code", true).await, "no more");
        // Nothing left to drop is no error.
        execute(&manager, &tables.child, "code").await.unwrap();
        tables.remove(&db).await;
    }

    // The constraint keeps the name the engine made of the former column.
    pub(super) async fn a_renamed_column_is_followed(variable: &str, tag: &str) {
        let Some(db) = connect(variable).await else {
            return;
        };
        let tables = Tables::of(tag);
        tables.create(&db, true).await;
        db.execute(
            &Table::alter()
                .table(Alias::new(&tables.child))
                .rename_column(Alias::new("code"), Alias::new("label"))
                .to_owned(),
        )
        .await
        .unwrap();

        assert!(!tables.takes_twice(&db, "label", true).await, "unique");
        execute(&SchemaManager::new(&db), &tables.child, "label")
            .await
            .unwrap();
        assert!(tables.takes_twice(&db, "label", true).await, "no more");
        tables.remove(&db).await;
    }

    // A uniqueness over several columns isn't the one of the column.
    pub(super) async fn a_uniqueness_over_several_columns_stays(variable: &str, tag: &str) {
        let Some(db) = connect(variable).await else {
            return;
        };
        let tables = Tables::of(tag);
        tables.remove(&db).await;
        db.execute(
            tables.definition(true).index(
                Index::create()
                    .name(format!("{}_both", tables.child))
                    .col(Alias::new("code"))
                    .col(Alias::new("place"))
                    .unique(),
            ),
        )
        .await
        .unwrap();

        execute(&SchemaManager::new(&db), &tables.child, "code")
            .await
            .unwrap();
        assert!(tables.takes_twice(&db, "code", true).await, "code alone");
        assert!(!tables.takes_twice(&db, "code", false).await, "both");
        tables.remove(&db).await;
    }

    // A `unique_together` on this one column is declared apart: it stays,
    // with the uniqueness it gives.
    pub(super) async fn a_unique_together_on_the_column_stays(variable: &str, tag: &str) {
        let Some(db) = connect(variable).await else {
            return;
        };
        let tables = Tables::of(tag);
        tables.create(&db, true).await;
        let declared = format!("{}_code_uniq", tables.child);
        db.execute(
            &Index::create()
                .name(&declared)
                .table(Alias::new(&tables.child))
                .col(Alias::new("code"))
                .unique()
                .to_owned(),
        )
        .await
        .unwrap();

        let manager = SchemaManager::new(&db);
        execute(&manager, &tables.child, "code").await.unwrap();
        assert!(manager.has_index(&tables.child, &declared).await.unwrap());
        assert!(!tables.takes_twice(&db, "code", true).await, "unique");

        // It was the only one left.
        db.execute(
            &Index::drop()
                .name(&declared)
                .table(Alias::new(&tables.child))
                .to_owned(),
        )
        .await
        .unwrap();
        assert!(tables.takes_twice(&db, "code", true).await, "no more");
        tables.remove(&db).await;
    }

    // The uniqueness of another column isn't touched.
    pub(super) async fn another_unique_column_stays(variable: &str, tag: &str) {
        let Some(db) = connect(variable).await else {
            return;
        };
        let tables = Tables::of(tag);
        tables.create(&db, true).await;
        execute(&SchemaManager::new(&db), &tables.child, "place")
            .await
            .unwrap();
        assert!(!tables.takes_twice(&db, "code", true).await, "unique");
        tables.remove(&db).await;
    }

    // The column holds a foreign key, which MySQL keeps on an index: the
    // uniqueness goes, the key stays.
    pub(super) async fn the_foreign_key_of_the_column_stays(variable: &str, tag: &str) {
        let Some(db) = connect(variable).await else {
            return;
        };
        let tables = Tables::of(tag);
        tables.remove(&db).await;
        db.execute(
            &Table::create()
                .table(Alias::new(&tables.parent))
                .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
                .to_owned(),
        )
        .await
        .unwrap();
        db.execute(
            tables.definition(true).foreign_key(
                ForeignKey::create()
                    .name(format!("{}_code_fkey", tables.child))
                    .from(Alias::new(&tables.child), Alias::new("code"))
                    .to(Alias::new(&tables.parent), Alias::new("id")),
            ),
        )
        .await
        .unwrap();

        execute(&SchemaManager::new(&db), &tables.child, "code")
            .await
            .unwrap();
        assert!(
            !tables.takes_twice(&db, "code", true).await,
            "no such parent"
        );
        db.execute(
            &Query::insert()
                .into_table(Alias::new(&tables.parent))
                .columns([Alias::new("id")])
                .values_panic([1i32.into()])
                .to_owned(),
        )
        .await
        .unwrap();
        assert!(tables.takes_twice(&db, "code", true).await, "no more");
        tables.remove(&db).await;
    }
}

macro_rules! on_server {
    ($module:ident, $feature:literal, $variable:literal) => {
        #[cfg(feature = $feature)]
        mod $module {
            use super::cases;

            #[tokio::test]
            async fn every_constraint_on_the_column_goes() {
                cases::every_constraint_on_the_column_goes($variable, "every").await;
            }

            #[tokio::test]
            async fn a_renamed_column_is_followed() {
                cases::a_renamed_column_is_followed($variable, "renamed").await;
            }

            #[tokio::test]
            async fn a_uniqueness_over_several_columns_stays() {
                cases::a_uniqueness_over_several_columns_stays($variable, "several").await;
            }

            #[tokio::test]
            async fn a_unique_together_on_the_column_stays() {
                cases::a_unique_together_on_the_column_stays($variable, "declared").await;
            }

            #[tokio::test]
            async fn another_unique_column_stays() {
                cases::another_unique_column_stays($variable, "another").await;
            }

            #[tokio::test]
            async fn the_foreign_key_of_the_column_stays() {
                cases::the_foreign_key_of_the_column_stays($variable, "key").await;
            }
        }
    };
}

on_server!(postgres, "postgres", "DATABASE_URL_PG");
on_server!(mysql, "mysql", "DATABASE_URL_MYSQL");
