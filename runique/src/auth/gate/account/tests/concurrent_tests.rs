use sea_orm::{ActiveModelTrait, ConnectionTrait, Database, IntoActiveModel, Schema, Value};

use super::*;
use crate::{
    auth::{
        gate::{
            test_support::fixtures::{account, as_rank, pk},
            write::bulk::{BulkChange, bulk_as},
        },
        permissions::group,
    },
    table_runique::create_eihwaz_history_table,
};

/// A database of this test's own, with the superuser 30, the dirigeants 32
/// and 34 and the admin 33. `None` when `key` isn't set: not asked for.
async fn two_dirigeants(key: &str) -> Option<ADb> {
    let Some(shared) = db_isolation::isolated_url(key).await else {
        eprintln!("SKIPPED: {key} is not set");
        return None;
    };
    let (server, rest) = shared.rsplit_once('/').expect("a database in the URL");
    let name = format!("{}_rank", rest.split('?').next().unwrap_or(rest));
    let conn = Database::connect(&shared).await.expect("reachable");
    for sql in [
        format!("DROP DATABASE IF EXISTS {name}"),
        format!("CREATE DATABASE {name}"),
    ] {
        conn.execute_unprepared(&sql).await.unwrap();
    }
    conn.close().await.unwrap();

    let conn = Database::connect(format!("{server}/{name}")).await.unwrap();
    let schema = Schema::new(conn.get_database_backend());
    for table in [
        schema.create_table_from_entity(user::Entity),
        schema.create_table_from_entity(group::Entity),
        schema.create_table_from_entity(group_rights::Entity),
        create_eihwaz_history_table(),
    ] {
        conn.execute(&table).await.unwrap();
    }
    for row in [
        account(30, Rang::Superuser),
        account(32, Rang::Dirigeant),
        account(33, Rang::Admin),
        account(34, Rang::Dirigeant),
    ] {
        row.into_active_model()
            .reset_all()
            .insert(&conn)
            .await
            .unwrap();
    }
    Some(ADb::from_connection(conn))
}

async fn active_dirigeants(db: &ADb) -> usize {
    user::Entity::find()
        .filter(Column::IsDirigeant.eq(true))
        .filter(Column::IsActive.eq(true))
        .all(db)
        .await
        .unwrap()
        .len()
}

/// Each change counts on the dirigeant the other takes away: one of the
/// two is refused, whichever comes first, whatever the path.
async fn one_dirigeant_stays(key: &str) {
    let Some(db) = two_dirigeants(key).await else {
        return;
    };
    let su = as_rank(30, Rang::Superuser);
    let (first, second) = ([pk(32)], [pk(34)]);
    let off = BulkChange::<user::Entity>::Set(Column::IsActive, Value::from(false));
    for round in 0..10 {
        let (a, b) = if round % 2 == 0 {
            tokio::join!(
                set_rank(&su, &first, Rang::Lambda, &db),
                set_rank(&su, &second, Rang::Lambda, &db),
            )
        } else {
            tokio::join!(
                set_rank(&su, &first, Rang::Lambda, &db),
                bulk_as::<user::Entity>(&su, &second, &off, &db),
            )
        };
        assert_eq!(
            (a.is_ok() ^ b.is_ok(), active_dirigeants(&db).await),
            (true, 1),
            "round {round}: {a:?} / {b:?}"
        );
        user::Entity::update_many()
            .col_expr(Column::IsDirigeant, Expr::value(true))
            .col_expr(Column::IsActive, Expr::value(true))
            .filter(Column::Id.is_in([pk(32), pk(34)]))
            .exec(&db)
            .await
            .unwrap();
    }
}

#[cfg(feature = "postgres")]
#[tokio::test]
async fn one_dirigeant_stays_on_postgres() {
    one_dirigeant_stays("DATABASE_URL_PG").await;
}

#[cfg(feature = "mysql")]
#[tokio::test]
async fn one_dirigeant_stays_on_mysql() {
    one_dirigeant_stays("DATABASE_URL_MYSQL").await;
}
