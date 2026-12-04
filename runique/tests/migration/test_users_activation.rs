//! `eihwaz_users` as the framework creates it — the database itself refuses an
//! active account that was never activated (`is_active` without
//! `activated_at`), and an account holding two ranks, whatever writes it:
//! checked here in raw SQL, without the ORM, on every engine available
//! (SQLite always, Postgres and MySQL when their container is).

use runique::{
    migrations_table::{ACTIVE_NEEDS_ACTIVATION, EihwazUsersMigration, ONE_RANK_AT_MOST},
    sea_orm::{ConnectionTrait, DatabaseConnection},
};
use sea_orm_migration::{MigrationTrait, SchemaManager};
use serial_test::serial;

use crate::helpers::{
    db, db_mysql, db_postgres,
    pk::{pk, pk_sql_literal, pk_sql_literal_pg},
};

async fn sql(db: &DatabaseConnection, statement: &str) -> Result<u64, String> {
    db.execute_unprepared(statement)
        .await
        .map(|r| r.rows_affected())
        .map_err(|e| e.to_string())
}

/// `id(n)`: the primary key literal for this engine.
async fn check_guarantee(db: &DatabaseConnection, id: impl Fn(u32) -> String) {
    let manager = SchemaManager::new(db);
    EihwazUsersMigration
        .up(&manager)
        .await
        .expect("users table");

    let insert = |n: u32, name: &str, active: bool| {
        format!(
            "INSERT INTO eihwaz_users (id, username, email, password, is_active, is_superuser) \
             VALUES ({}, '{name}', '{name}@example.com', 'h', {active}, FALSE)",
            id(n)
        )
    };

    let refused = |r: Result<u64, String>| {
        let e = r.expect_err("refused by the database");
        assert!(
            e.contains(ACTIVE_NEEDS_ACTIVATION),
            "refused for the right reason: {e}"
        );
    };

    // Active and never activated: refused on insert and on update.
    refused(sql(db, &insert(3, "fake_active", true)).await);
    sql(db, &insert(4, "pending", false)).await.unwrap();
    refused(
        sql(
            db,
            "UPDATE eihwaz_users SET is_active = TRUE WHERE username = 'pending'",
        )
        .await,
    );

    // Allowed: activation by its owner, block and unblock by the staff.
    sql(
        db,
        "UPDATE eihwaz_users SET is_active = TRUE, activated_at = CURRENT_TIMESTAMP \
         WHERE username = 'pending'",
    )
    .await
    .unwrap();
    sql(
        db,
        "UPDATE eihwaz_users SET is_active = FALSE WHERE username = 'pending'",
    )
    .await
    .unwrap();
    sql(
        db,
        "UPDATE eihwaz_users SET is_active = TRUE WHERE username = 'pending'",
    )
    .await
    .unwrap();
}

/// At most one of superuser, dirigeant, admin: every single rank and none
/// pass, every pair and the three are refused, on insert and on update.
/// Runs after `check_guarantee`, on the table it created.
async fn check_one_rank(db: &DatabaseConnection, id: impl Fn(u32) -> String) {
    let insert = |n: u32, (superuser, dirigeant, admin): (bool, bool, bool)| {
        format!(
            "INSERT INTO eihwaz_users (id, username, email, password, is_superuser, is_dirigeant, is_admin) \
             VALUES ({}, 'r{n}', 'r{n}@example.com', 'h', {superuser}, {dirigeant}, {admin})",
            id(n)
        )
    };
    for (n, ranks) in [
        (10, (false, false, false)),
        (11, (true, false, false)),
        (12, (false, true, false)),
        (13, (false, false, true)),
    ] {
        sql(db, &insert(n, ranks)).await.expect("one rank at most");
    }
    for (n, ranks) in [
        (14, (true, true, false)),
        (15, (false, true, true)),
        (16, (true, false, true)),
        (17, (true, true, true)),
    ] {
        let e = sql(db, &insert(n, ranks)).await.expect_err("two ranks");
        assert!(e.contains(ONE_RANK_AT_MOST), "{ranks:?}: {e}");
    }
    let e = sql(
        db,
        "UPDATE eihwaz_users SET is_admin = TRUE WHERE username = 'r12'",
    )
    .await
    .expect_err("a second rank on update");
    assert!(e.contains(ONE_RANK_AT_MOST), "{e}");
}

#[tokio::test]
#[serial]
async fn sqlite_refuses_an_active_account_never_activated() {
    let conn = db::fresh_db().await;
    check_guarantee(&conn, pk_sql_literal).await;
    check_one_rank(&conn, pk_sql_literal).await;
}

#[tokio::test]
#[serial]
async fn postgres_refuses_an_active_account_never_activated() {
    let Some(conn) = db_postgres::connect().await else {
        return;
    };
    sql(&conn, "DROP TABLE IF EXISTS eihwaz_users CASCADE")
        .await
        .unwrap();
    check_guarantee(&conn, pk_sql_literal_pg).await;
    check_one_rank(&conn, pk_sql_literal_pg).await;
    sql(&conn, "DROP TABLE IF EXISTS eihwaz_users CASCADE")
        .await
        .unwrap();
}

/// Drops `eihwaz_users` despite the tables of other tests referencing it on the
/// shared MySQL. `FOREIGN_KEY_CHECKS` is a per-connection variable and the
/// connection is a pool: the transaction pins `SET`/`DROP`/`SET` to a single
/// connection (the `DROP` commits it implicitly, the connection stays the same).
async fn drop_users_mysql(db: &DatabaseConnection) {
    crate::helpers::db_mysql::drop_users_and_dependents(db).await;
}

#[tokio::test]
#[serial]
async fn mysql_refuses_an_active_account_never_activated() {
    let Some(conn) = db_mysql::connect().await else {
        return;
    };
    drop_users_mysql(&conn).await;
    // A UUID is stored as BINARY(16) on MySQL: the hex literal, as on SQLite.
    check_guarantee(&conn, pk_sql_literal).await;
    check_one_rank(&conn, pk_sql_literal).await;
    drop_users_mysql(&conn).await;
}

// An account inserted without an id gets one: from the database for an
// integer key, from the model itself for a UUID key (`pk-uuid`), whoever
// inserts it — a project's own registration form sets no id.
#[tokio::test]
#[serial]
async fn an_account_inserted_without_an_id_gets_one() {
    use runique::{
        auth::user::ActiveModel,
        sea_orm::{ActiveModelTrait, ActiveValue::Set},
    };

    let conn = db::fresh_db().await;
    EihwazUsersMigration
        .up(&SchemaManager::new(&conn))
        .await
        .expect("users table");
    let insert = |name: &str| ActiveModel {
        username: Set(name.into()),
        email: Set(format!("{name}@example.com")),
        password: Set("h".into()),
        is_active: Set(false),
        is_dirigeant: Set(false),
        is_admin: Set(false),
        is_superuser: Set(false),
        ..Default::default()
    };
    let first = insert("first").insert(&conn).await.expect("inserted");
    let second = insert("second").insert(&conn).await.expect("inserted");
    assert_ne!(first.id, second.id, "each account has its own id");

    // An id the writer sets itself is kept, whatever the type of the key.
    let own = ActiveModel {
        id: Set(pk(77)),
        ..insert("own")
    };
    assert_eq!(own.insert(&conn).await.expect("inserted").id, pk(77));
}
