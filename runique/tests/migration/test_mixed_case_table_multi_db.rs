//! What Runique does with a table whose declared name has an upper-case
//! letter (`"Rq_Case_Items"`): `model!{}` accepts it and keeps accepting it,
//! so every engine must treat it the same way.
//!
//! Tables are created the way a generated migration creates them (the key
//! inline in `Table::create`, named `{table}_{column}_{target}_fkey`; the
//! index named `idx_{table}_{column}`), and rows go in and come back through
//! the entities `model!{}` generates.
//!
//! Each case runs on two MySQL servers: the usual one, and `mysql_lower`,
//! which lower-cases table names (`lower_case_table_names=1`) as MySQL does
//! on Windows. Runique's own code is the same on every system; the server is
//! what differs.
//!
//! Postgres/MySQL need `docker compose up -d` and `DATABASE_URL_PG` /
//! `DATABASE_URL_MYSQL` / `DATABASE_URL_MYSQL_LOWER` in `.env.test`; without
//! them those tests return early.

use crate::helpers::{db, db_mysql, db_postgres};
use runique::sea_orm::{
    ConnectionTrait, DatabaseConnection,
    sea_query::{Alias, ColumnDef, Expr, ExprTrait, ForeignKey, Index, Query, Table},
};
use sea_orm_migration::SchemaManager;
use serial_test::serial;

const OWNERS: &str = "Rq_Case_Owners";
const ITEMS: &str = "Rq_Case_Items";
const INDEX: &str = "idx_Rq_Case_Items_item_label";

mod shop_owner {
    use runique::prelude::*;

    model! {
        ShopOwner,
        table: "Rq_Case_Owners",
        pk: id => i32,
        {
            label: text [required, max_length: 100],
        }
    }

    pub async fn insert(
        db: &runique::sea_orm::DatabaseConnection,
        label: &str,
    ) -> Result<Model, runique::sea_orm::DbErr> {
        ActiveModel {
            label: Set(label.to_string()),
            ..Default::default()
        }
        .insert(db)
        .await
    }
}

mod shop_item {
    use runique::prelude::*;

    model! {
        ShopItem,
        table: "Rq_Case_Items",
        pk: id => i32,
        {
            item_label: text [required, max_length: 100],
            shop_owner_id: int [required],
        },
        relations: {
            belongs_to: shop_owner via shop_owner_id [restrict],
        }
    }

    pub async fn insert(
        db: &runique::sea_orm::DatabaseConnection,
        label: &str,
        owner: i32,
    ) -> Result<Model, runique::sea_orm::DbErr> {
        ActiveModel {
            item_label: Set(label.to_string()),
            shop_owner_id: Set(owner),
            ..Default::default()
        }
        .insert(db)
        .await
    }
}

use runique::sea_orm::EntityTrait;

async fn drop_tables(db: &DatabaseConnection) {
    // The child goes first: the key holds the parent.
    for table in [ITEMS, OWNERS] {
        let drop = Table::drop()
            .table(Alias::new(table))
            .if_exists()
            .to_owned();
        db.execute(&drop).await.expect("drop a test table");
    }
}

fn id_column() -> ColumnDef {
    let mut id = ColumnDef::new(Alias::new("id"));
    id.integer().not_null().auto_increment().primary_key();
    id
}

async fn create_owners(db: &DatabaseConnection) {
    db.execute(
        &Table::create()
            .table(Alias::new(OWNERS))
            .col(&mut id_column())
            .col(
                ColumnDef::new(Alias::new("label"))
                    .string_len(100)
                    .not_null(),
            )
            .to_owned(),
    )
    .await
    .expect("create the parent table");
}

/// The child table, with its key built from what `model!{}` declares for the
/// relation, named the way a generated migration names it.
async fn create_items(db: &DatabaseConnection) {
    let declared = shop_item::schema();
    let fk = &declared.foreign_keys[0];
    let name = format!("{ITEMS}_{}_{}_fkey", fk.from_column, fk.to_table);
    db.execute(
        &Table::create()
            .table(Alias::new(ITEMS))
            .col(&mut id_column())
            .col(
                ColumnDef::new(Alias::new("item_label"))
                    .string_len(100)
                    .not_null(),
            )
            .col(
                ColumnDef::new(Alias::new("shop_owner_id"))
                    .integer()
                    .not_null(),
            )
            .foreign_key(
                ForeignKey::create()
                    .name(&name)
                    .from(Alias::new(ITEMS), Alias::new(fk.from_column.as_str()))
                    .to(
                        Alias::new(fk.to_table.as_str()),
                        Alias::new(fk.to_column.as_str()),
                    )
                    .on_delete(fk.on_delete.clone())
                    .on_update(fk.on_update.clone()),
            )
            .to_owned(),
    )
    .await
    .expect("create the child table");
}

async fn fresh_tables(db: &DatabaseConnection) {
    drop_tables(db).await;
    create_owners(db).await;
    create_items(db).await;
}

/// Runs a case on SQLite, Postgres and the two MySQL servers; the last three
/// return early without their URL.
macro_rules! on_every_engine {
    ($module:ident, $case:ident) => {
        mod $module {
            use super::*;

            #[tokio::test]
            async fn on_sqlite() {
                $case(&db::fresh_db().await).await;
            }

            #[tokio::test]
            #[serial]
            async fn on_postgres() {
                let Some(db) = db_postgres::connect().await else {
                    return;
                };
                $case(&db).await;
            }

            #[tokio::test]
            #[serial]
            async fn on_mysql() {
                let Some(db) = db_mysql::connect().await else {
                    return;
                };
                $case(&db).await;
            }

            #[tokio::test]
            #[serial]
            async fn on_mysql_lower() {
                let Some(db) = db_mysql::connect_lower().await else {
                    return;
                };
                $case(&db).await;
            }
        }
    };
}

// 1. One row in a table whose name has an upper-case letter, read back by
// the entity, by id and by listing.
async fn a_row_is_written_and_read(db: &DatabaseConnection) {
    drop_tables(db).await;
    create_owners(db).await;

    let saved = shop_owner::insert(db, "main").await.expect("insert");
    let by_id = shop_owner::Entity::find_by_id(saved.id)
        .one(db)
        .await
        .expect("read")
        .expect("the row is there");
    let all = shop_owner::Entity::find().all(db).await.expect("list");
    drop_tables(db).await;

    assert_eq!(by_id.label, "main");
    assert_eq!(by_id.id, saved.id);
    assert_eq!(all.len(), 1);
}
on_every_engine!(one_row, a_row_is_written_and_read);

// 2. Two such tables linked by a key: the declared key points to the right
// table and column, a child row is written and read (also through the
// relation), and a child pointing to no parent is refused.
async fn two_tables_with_a_key(db: &DatabaseConnection) {
    let declared = shop_item::schema();
    assert_eq!(declared.foreign_keys.len(), 1);
    assert_eq!(declared.foreign_keys[0].from_column, "shop_owner_id");
    assert_eq!(declared.foreign_keys[0].to_table, OWNERS);
    assert_eq!(declared.foreign_keys[0].to_column, "id");

    fresh_tables(db).await;
    let owner = shop_owner::insert(db, "main").await.expect("insert parent");
    let item = shop_item::insert(db, "chair", owner.id)
        .await
        .expect("insert child");

    let read = shop_item::Entity::find_by_id(item.id)
        .one(db)
        .await
        .expect("read child")
        .expect("the child is there");
    let joined = shop_item::Entity::find()
        .find_also_related(shop_owner::Entity)
        .all(db)
        .await
        .expect("read through the relation");
    let orphan = shop_item::insert(db, "ghost", owner.id + 1000).await;
    let items = shop_item::Entity::find().all(db).await.expect("list");
    drop_tables(db).await;

    assert_eq!(read.item_label, "chair");
    assert_eq!(read.shop_owner_id, owner.id);
    assert_eq!(joined.len(), 1);
    assert_eq!(joined[0].1.as_ref().map(|o| o.label.as_str()), Some("main"));
    assert!(orphan.is_err(), "the key must refuse a missing parent");
    assert_eq!(items.len(), 1, "the refused row must not be written");
}
on_every_engine!(linked_tables, two_tables_with_a_key);

// 3. An index on a column of such a table is created, then removed.
async fn an_index_is_created_then_removed(db: &DatabaseConnection) {
    fresh_tables(db).await;
    let manager = SchemaManager::new(db);

    let before = manager.has_index(ITEMS, INDEX).await.expect("has_index");
    manager
        .create_index(
            Index::create()
                .name(INDEX)
                .table(Alias::new(ITEMS))
                .col(Alias::new("item_label"))
                .to_owned(),
        )
        .await
        .expect("create the index");
    let created = manager.has_index(ITEMS, INDEX).await.expect("has_index");
    manager
        .drop_index(
            Index::drop()
                .name(INDEX)
                .table(Alias::new(ITEMS))
                .to_owned(),
        )
        .await
        .expect("drop the index");
    let removed = manager.has_index(ITEMS, INDEX).await.expect("has_index");
    drop_tables(db).await;

    assert!(!before);
    assert!(created, "the index must exist after its creation");
    assert!(!removed, "the index must be gone after its removal");
}
on_every_engine!(index, an_index_is_created_then_removed);

// 4. MySQL only. The check `unless_mysql_fk` writes into a migration looks
// for the key in `information_schema.KEY_COLUMN_USAGE` by the table name as
// declared. The same query, typed.
async fn has_key(db: &DatabaseConnection, table: &str, column: &str) -> bool {
    db.query_one(
        &Query::select()
            .expr(Expr::val(1))
            .from((
                Alias::new("information_schema"),
                Alias::new("KEY_COLUMN_USAGE"),
            ))
            .and_where(Expr::col(Alias::new("TABLE_SCHEMA")).eq(Expr::cust("DATABASE()")))
            .and_where(Expr::col(Alias::new("TABLE_NAME")).eq(table))
            .and_where(Expr::col(Alias::new("COLUMN_NAME")).eq(column))
            .and_where(Expr::col(Alias::new("REFERENCED_TABLE_NAME")).is_not_null())
            .to_owned(),
    )
    .await
    .expect("query KEY_COLUMN_USAGE")
    .is_some()
}

async fn the_mysql_key_check_finds_the_key(db: &DatabaseConnection) {
    fresh_tables(db).await;
    let on_the_key = has_key(db, ITEMS, "shop_owner_id").await;
    let on_a_plain_column = has_key(db, ITEMS, "item_label").await;
    let on_the_parent = has_key(db, OWNERS, "id").await;
    drop_tables(db).await;

    assert!(on_the_key, "the key must be found under the declared name");
    assert!(!on_a_plain_column, "a column without a key must not match");
    assert!(
        !on_the_parent,
        "the parent's primary key is not a foreign key"
    );
}

#[tokio::test]
#[serial]
async fn the_mysql_key_check_finds_the_key_on_mysql() {
    let Some(db) = db_mysql::connect().await else {
        return;
    };
    the_mysql_key_check_finds_the_key(&db).await;
}

#[tokio::test]
#[serial]
async fn the_mysql_key_check_finds_the_key_on_mysql_lower() {
    let Some(db) = db_mysql::connect_lower().await else {
        return;
    };
    the_mysql_key_check_finds_the_key(&db).await;
}

// 5. `has_table` with the name as declared: true once created, false once
// dropped.
async fn has_table_answers_with_the_declared_name(db: &DatabaseConnection) {
    drop_tables(db).await;
    let manager = SchemaManager::new(db);
    let before = (
        manager.has_table(OWNERS).await.expect("has_table"),
        manager.has_table(ITEMS).await.expect("has_table"),
    );

    fresh_tables(db).await;
    let created = (
        manager.has_table(OWNERS).await.expect("has_table"),
        manager.has_table(ITEMS).await.expect("has_table"),
    );

    drop_tables(db).await;
    let dropped = (
        manager.has_table(OWNERS).await.expect("has_table"),
        manager.has_table(ITEMS).await.expect("has_table"),
    );

    assert_eq!(before, (false, false));
    assert_eq!(created, (true, true));
    assert_eq!(dropped, (false, false));
}
on_every_engine!(has_table, has_table_answers_with_the_declared_name);

// 6. The way back: the child goes before the parent, without error, and
// with rows in them.
async fn the_tables_go_child_first(db: &DatabaseConnection) {
    fresh_tables(db).await;
    let owner = shop_owner::insert(db, "main").await.expect("insert parent");
    shop_item::insert(db, "chair", owner.id)
        .await
        .expect("insert child");
    let manager = SchemaManager::new(db);

    let child = manager
        .drop_table(Table::drop().table(Alias::new(ITEMS)).to_owned())
        .await;
    let parent = manager
        .drop_table(Table::drop().table(Alias::new(OWNERS)).to_owned())
        .await;
    let left = (
        manager.has_table(ITEMS).await.expect("has_table"),
        manager.has_table(OWNERS).await.expect("has_table"),
    );
    drop_tables(db).await;

    assert!(child.is_ok(), "{child:?}");
    assert!(parent.is_ok(), "{parent:?}");
    assert_eq!(left, (false, false));
}
on_every_engine!(way_back, the_tables_go_child_first);

// Dropping the parent first is refused where a key holds it. SQLite does not
// refuse it (it only checks the key rows), so the case is for the two servers.
async fn the_parent_cannot_go_before_the_child(db: &DatabaseConnection) {
    fresh_tables(db).await;
    let wrong_order = db
        .execute(&Table::drop().table(Alias::new(OWNERS)).to_owned())
        .await;
    let still_there = SchemaManager::new(db)
        .has_table(OWNERS)
        .await
        .expect("has_table");
    drop_tables(db).await;

    assert!(wrong_order.is_err(), "the key must hold the parent");
    assert!(still_there);
}

#[tokio::test]
#[serial]
async fn the_parent_cannot_go_before_the_child_on_postgres() {
    let Some(db) = db_postgres::connect().await else {
        return;
    };
    the_parent_cannot_go_before_the_child(&db).await;
}

#[tokio::test]
#[serial]
async fn the_parent_cannot_go_before_the_child_on_mysql() {
    let Some(db) = db_mysql::connect().await else {
        return;
    };
    the_parent_cannot_go_before_the_child(&db).await;
}

#[tokio::test]
#[serial]
async fn the_parent_cannot_go_before_the_child_on_mysql_lower() {
    let Some(db) = db_mysql::connect_lower().await else {
        return;
    };
    the_parent_cannot_go_before_the_child(&db).await;
}
