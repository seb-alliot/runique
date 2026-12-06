//! `add_in_place` and `drop_in_place` on the engines that can run them,
//! against the server `.env.test` names; without its address the test is
//! skipped, as the other tests on a server are. What is checked is the
//! database: a key that is there refuses a row that points nowhere.
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, ColumnDef, ForeignKey, ForeignKeyCreateStatement, Query, Table};

use super::{add_in_place, drop_in_place, rename};

/// The connection to the server `variable` names, `None` without it.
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

/// What a test works on: its own two tables, so that tests on one server
/// never meet.
struct Tables {
    parent: String,
    child: String,
    key: String,
}

impl Tables {
    fn of(tag: &str) -> Self {
        Self {
            parent: format!("rq_key_{tag}_parent"),
            child: format!("rq_key_{tag}_child"),
            key: format!("rq_key_{tag}_child_parent_id_fkey"),
        }
    }

    fn statement(&self, table: &str) -> ForeignKeyCreateStatement {
        ForeignKey::create()
            .name(&self.key)
            .from(Alias::new(table), Alias::new("parent_id"))
            .to(Alias::new(&self.parent), Alias::new("id"))
            .to_owned()
    }

    /// Both tables created empty, the child holding the key or not.
    async fn create(&self, db: &DatabaseConnection, with_key: bool) {
        self.remove(db).await;
        let table = |name: &str| {
            Table::create()
                .table(Alias::new(name))
                .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
                .to_owned()
        };
        db.execute(&table(&self.parent)).await.unwrap();
        let mut child = table(&self.child);
        child.col(ColumnDef::new(Alias::new("parent_id")).integer().not_null());
        if with_key {
            child.foreign_key(&mut self.statement(&self.child));
        }
        db.execute(&child).await.unwrap();
    }

    async fn remove(&self, db: &DatabaseConnection) {
        for name in [&self.child, &self.parent] {
            db.execute(&Table::drop().table(Alias::new(name)).if_exists().to_owned())
                .await
                .unwrap();
        }
    }

    /// Whether the child takes a row whose parent does not exist; the row
    /// is taken away again.
    async fn takes_an_orphan(&self, db: &DatabaseConnection) -> bool {
        let taken = db
            .execute(
                &Query::insert()
                    .into_table(Alias::new(&self.child))
                    .columns([Alias::new("id"), Alias::new("parent_id")])
                    .values_panic([1i32.into(), 999i32.into()])
                    .to_owned(),
            )
            .await
            .is_ok();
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

async fn a_key_added_in_place_is_enforced(variable: &str, tag: &str) {
    let Some(db) = connect(variable).await else {
        return;
    };
    let tables = Tables::of(tag);
    tables.create(&db, false).await;
    assert!(tables.takes_an_orphan(&db).await, "no key yet");

    add_in_place(&SchemaManager::new(&db), tables.statement(&tables.child))
        .await
        .unwrap();
    assert!(!tables.takes_an_orphan(&db).await, "the key is added");
    tables.remove(&db).await;
}

async fn a_key_that_cannot_be_added_is_an_error(variable: &str, tag: &str) {
    let Some(db) = connect(variable).await else {
        return;
    };
    let tables = Tables::of(tag);
    tables.create(&db, false).await;

    let error = add_in_place(
        &SchemaManager::new(&db),
        tables.statement(&format!("{}_missing", tables.child)),
    )
    .await;
    assert!(error.is_err(), "the table of the key does not exist");
    tables.remove(&db).await;
}

async fn a_key_dropped_in_place_is_no_more_enforced(variable: &str, tag: &str) {
    let Some(db) = connect(variable).await else {
        return;
    };
    let tables = Tables::of(tag);
    tables.create(&db, true).await;
    assert!(!tables.takes_an_orphan(&db).await, "the key is there");

    drop_in_place(&SchemaManager::new(&db), &tables.child, &tables.key)
        .await
        .unwrap();
    assert!(tables.takes_an_orphan(&db).await, "the key is dropped");
    tables.remove(&db).await;
}

async fn a_key_that_is_not_there_cannot_be_dropped(variable: &str, tag: &str) {
    let Some(db) = connect(variable).await else {
        return;
    };
    let tables = Tables::of(tag);
    tables.create(&db, true).await;

    let error = drop_in_place(&SchemaManager::new(&db), &tables.child, "rq_key_unknown").await;
    assert!(error.is_err(), "no such key");
    assert!(!tables.takes_an_orphan(&db).await, "the key is still there");
    tables.remove(&db).await;
}

async fn a_renamed_key_takes_its_new_name_and_still_holds(variable: &str, tag: &str) {
    let Some(db) = connect(variable).await else {
        return;
    };
    let tables = Tables::of(tag);
    tables.create(&db, true).await;
    let manager = SchemaManager::new(&db);
    let renamed = format!("{}_renamed", tables.key);
    let mut new_key = tables.statement(&tables.child);
    new_key.name(&renamed);

    rename::execute(&manager, &tables.child, &tables.key, new_key)
        .await
        .unwrap();
    assert!(
        !tables.takes_an_orphan(&db).await,
        "the key is still enforced"
    );
    // The old name is gone, the new one reaches the key.
    assert!(
        drop_in_place(&manager, &tables.child, &tables.key)
            .await
            .is_err()
    );
    drop_in_place(&manager, &tables.child, &renamed)
        .await
        .unwrap();
    assert!(
        tables.takes_an_orphan(&db).await,
        "the key was the renamed one"
    );
    tables.remove(&db).await;
}

macro_rules! on_server {
    ($module:ident, $feature:literal, $variable:literal) => {
        #[cfg(feature = $feature)]
        mod $module {
            #[tokio::test]
            async fn a_key_added_in_place_is_enforced() {
                super::a_key_added_in_place_is_enforced($variable, "add").await;
            }

            #[tokio::test]
            async fn a_key_that_cannot_be_added_is_an_error() {
                super::a_key_that_cannot_be_added_is_an_error($variable, "add_err").await;
            }

            #[tokio::test]
            async fn a_key_dropped_in_place_is_no_more_enforced() {
                super::a_key_dropped_in_place_is_no_more_enforced($variable, "drop").await;
            }

            #[tokio::test]
            async fn a_renamed_key_takes_its_new_name_and_still_holds() {
                super::a_renamed_key_takes_its_new_name_and_still_holds($variable, "rename").await;
            }

            #[tokio::test]
            async fn a_key_that_is_not_there_cannot_be_dropped() {
                super::a_key_that_is_not_there_cannot_be_dropped($variable, "drop_err").await;
            }
        }
    };
}

on_server!(postgres, "postgres", "DATABASE_URL_PG");
on_server!(mysql, "mysql", "DATABASE_URL_MYSQL");
