//! A foreign key added to or removed from an existing table, through the
//! functions a generated migration calls (`migration::runtime`).
//!
//! PostgreSQL and MySQL do it in place. They refuse to drop a table as long
//! as a key points to it, even when both tables are empty: removing the key
//! first is what makes the drop possible. SQLite can't change the keys of an
//! existing table: the table is written again with the key, or without it.
//!
//! The tables carry Runique's primary key type, so the suites run under
//! `big-pk` and `pk-uuid` exercise a key to a `bigint` and to a `uuid`.
//!
//! Postgres/MySQL need `docker compose -f docker-compose.yml up -d` and their
//! URL in `.env.test`; without it, those tests return early.

use runique::sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, DbErr, Statement};
use runique_cli::migration::runtime::{
    add_foreign_key, drop_foreign_key, key_changes_supported, remove_foreign_key,
};
use runique_i18n::tf;
use sea_orm_migration::SchemaManager;
use sea_query::{Alias, ColumnDef, ForeignKey, ForeignKeyCreateStatement, Table};
use serial_test::serial;

use crate::helpers::{db, db_mysql, db_postgres};

const PARENT: &str = "rq_keys_parent";
const CHILD: &str = "rq_keys_child";
const KEY: &str = "rq_keys_child_parent_id_rq_keys_parent_fkey";

fn key() -> ForeignKeyCreateStatement {
    ForeignKey::create()
        .name(KEY)
        .from(Alias::new(CHILD), Alias::new("parent_id"))
        .to(Alias::new(PARENT), Alias::new("id"))
        .to_owned()
}

async fn drop_both(db: &DatabaseConnection) {
    for table in [CHILD, PARENT] {
        let drop = Table::drop()
            .table(Alias::new(table))
            .if_exists()
            .to_owned();
        db.execute(&drop).await.expect("drop a test table");
    }
}

/// A column of the type of Runique's primary key: `i32` by default, `i64`
/// with `big-pk`, `Uuid` with `pk-uuid`. The key under test then points to
/// what a model's key points to under each variant.
fn pk_typed(name: &str) -> ColumnDef {
    let mut column = ColumnDef::new(Alias::new(name));
    #[cfg(feature = "pk-uuid")]
    column.uuid();
    #[cfg(all(feature = "big-pk", not(feature = "pk-uuid")))]
    column.big_integer();
    #[cfg(not(any(feature = "big-pk", feature = "pk-uuid")))]
    column.integer();
    column
}

/// Two empty tables, no key between them yet.
async fn two_tables(db: &DatabaseConnection) {
    drop_both(db).await;
    for (table, extra) in [(PARENT, None), (CHILD, Some("parent_id"))] {
        let mut create = Table::create();
        create
            .table(Alias::new(table))
            .col(pk_typed("id").not_null().primary_key());
        if let Some(column) = extra {
            create.col(pk_typed(column));
        }
        db.execute(&create.to_owned())
            .await
            .expect("create a test table");
    }
}

async fn drop_parent(db: &DatabaseConnection) -> Result<(), runique::sea_orm::DbErr> {
    db.execute(&Table::drop().table(Alias::new(PARENT)).to_owned())
        .await
        .map(|_| ())
}

/// Whether `CHILD` has a key to `PARENT`. A server refuses to drop the
/// parent as long as there is one; SQLite lists the keys of a table.
async fn has_the_key(db: &DatabaseConnection) -> bool {
    if db.get_database_backend() == DbBackend::Sqlite {
        let keys = db
            .query_all_raw(Statement::from_string(
                DbBackend::Sqlite,
                format!("PRAGMA foreign_key_list({CHILD})"),
            ))
            .await
            .expect("list the keys");
        return !keys.is_empty();
    }
    drop_parent(db).await.is_err()
}

/// The key is added, then removed, and the parent can go.
async fn a_key_is_added_then_removed(db: &DatabaseConnection) {
    two_tables(db).await;
    let manager = SchemaManager::new(db);

    add_foreign_key(&manager, CHILD, key())
        .await
        .expect("add the key");
    let added = has_the_key(db).await;

    remove_foreign_key(&manager, CHILD, key())
        .await
        .expect("remove the key");
    let left = has_the_key(db).await;
    drop_both(db).await;

    assert!(added && !left, "added: {added}, left: {left}");
}

#[tokio::test]
#[serial]
async fn a_key_is_added_then_removed_on_postgres() {
    let Some(db) = db_postgres::connect().await else {
        return;
    };
    a_key_is_added_then_removed(&db).await;
}

#[tokio::test]
#[serial]
async fn a_key_is_added_then_removed_on_mysql() {
    let Some(db) = db_mysql::connect().await else {
        return;
    };
    a_key_is_added_then_removed(&db).await;
}

// SQLite keeps the keys in the definition of the table, which is written
// again: with the key, then without it.
#[tokio::test]
#[serial]
async fn a_key_is_added_then_removed_on_sqlite() {
    a_key_is_added_then_removed(&db::fresh_db().await).await;
}

// A migration generated before `remove_foreign_key` gives the name of the
// key and nothing else, and SQLite keeps no name: refused, the key still
// there. The servers find it.
async fn a_key_asked_by_its_name(db: &DatabaseConnection, refused: bool) {
    two_tables(db).await;
    let manager = SchemaManager::new(db);
    key_changes_supported(&manager, CHILD).expect("every engine changes keys");
    add_foreign_key(&manager, CHILD, key())
        .await
        .expect("add the key");

    let removed = drop_foreign_key(&manager, CHILD, KEY).await;
    let left = has_the_key(db).await;
    drop_both(db).await;

    if refused {
        let refusal = DbErr::Custom(tf(
            runique_i18n::keys::cli::migrate::error::SQLITE_KEY_NAME,
            &[CHILD, KEY],
        ));
        assert_eq!(removed.unwrap_err().to_string(), refusal.to_string());
    } else {
        removed.expect("remove the key");
    }
    assert_eq!(left, refused);
}

#[tokio::test]
#[serial]
async fn a_key_asked_by_its_name_is_refused_on_sqlite() {
    a_key_asked_by_its_name(&db::fresh_db().await, true).await;
}

#[tokio::test]
#[serial]
async fn a_key_asked_by_its_name_is_removed_on_postgres() {
    let Some(db) = db_postgres::connect().await else {
        return;
    };
    a_key_asked_by_its_name(&db, false).await;
}

#[tokio::test]
#[serial]
async fn a_key_asked_by_its_name_is_removed_on_mysql() {
    let Some(db) = db_mysql::connect().await else {
        return;
    };
    a_key_asked_by_its_name(&db, false).await;
}
