//! `pk: (a, b)`: the primary key is made of fields the model declares, in the
//! order given, on the entity as in the schema.
mod day_stat {
    use runique::prelude::*;

    model! {
        DayStat,
        table: "key_day_stats",
        columns: camelCase,
        pk: (guild_id, day, slot),
        {
            total: int [required],
            day: date [required],
            guild_id: text [required],
            slot: int [default: 3],
        }
    }
}

use runique::{
    chrono::NaiveDate,
    prelude::DbErr,
    sea_orm::{
        ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseBackend, EntityTrait, Iterable,
        PrimaryKeyArity, PrimaryKeyToColumn, PrimaryKeyTrait, Schema, Set,
    },
};

use crate::helpers::db;

fn day(n: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, n).unwrap()
}

#[test]
fn the_entity_has_the_key_in_the_order_of_the_model() {
    type Key = <day_stat::PrimaryKey as PrimaryKeyTrait>::ValueType;
    assert_eq!(<Key as PrimaryKeyArity>::ARITY, 3);
    assert!(!day_stat::PrimaryKey::auto_increment());
    let columns: Vec<&str> = day_stat::PrimaryKey::iter()
        .map(|key| key.into_column().json_key())
        .collect();
    assert_eq!(columns, ["guild_id", "day", "slot"]);
}

#[test]
fn the_schema_names_the_fields_of_the_key() {
    let schema = day_stat::schema();
    assert!(schema.primary_key.is_none());
    assert_eq!(schema.key_fields, ["guild_id", "day", "slot"]);
    // They stay columns of the model, asked for like the others.
    let columns: Vec<&str> = schema.columns.iter().map(|c| c.name.as_str()).collect();
    for field in ["total", "day", "guild_id", "slot"] {
        assert!(columns.contains(&field), "{field}");
    }
    assert_eq!(day_stat::PRIMARY_KEY, "");
}

#[tokio::test]
async fn a_row_is_written_found_changed_and_deleted_by_its_whole_key() {
    let db = db::fresh_db().await;
    db.execute(&Schema::new(DatabaseBackend::Sqlite).create_table_from_entity(day_stat::Entity))
        .await
        .unwrap();
    for (guild, n) in [("111", 20), ("111", 21), ("222", 20)] {
        day_stat::ActiveModel {
            guild_id: Set(guild.into()),
            day: Set(day(n)),
            total: Set(1),
            // The slot is left to its default.
            ..Default::default()
        }
        .insert(&db)
        .await
        .unwrap();
    }

    let key = ("111".to_string(), day(20), 3);
    let row = day_stat::Entity::find_by_id(key.clone())
        .one(&db)
        .await
        .unwrap()
        .expect("the row of that key");
    let mut row: day_stat::ActiveModel = row.into();
    row.total = Set(9);
    row.update(&db).await.unwrap();
    let totals: Vec<i32> = day_stat::Entity::find()
        .all(&db)
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.total)
        .collect();
    assert_eq!(totals.iter().filter(|total| **total == 9).count(), 1);

    let deleted = day_stat::Entity::delete_by_id(key).exec(&db).await.unwrap();
    assert_eq!(deleted.rows_affected, 1);
    assert_eq!(day_stat::Entity::find().all(&db).await.unwrap().len(), 2);
}

#[tokio::test]
async fn a_row_without_a_field_of_its_key_is_not_inserted() {
    let db = db::fresh_db().await;
    let error = day_stat::ActiveModel {
        guild_id: Set("111".into()),
        total: Set(1),
        ..Default::default()
    }
    .insert(&db)
    .await
    .unwrap_err();
    assert_eq!(error, DbErr::AttrNotSet("day".into()));
}
