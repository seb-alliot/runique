use sea_orm::{ActiveModelTrait, Set, entity::prelude::*};

use super::*;
use crate::search;

// Test model definition
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub username: String,
    pub age: i32,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

#[tokio::test]
async fn test_querybuilder_all() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;

    let user = ActiveModel {
        username: Set("alice".to_string()),
        age: Set(25),
        ..Default::default()
    };
    user.insert(&db).await?;

    let users = RuniqueQueryBuilder::new(Entity::find()).all(&db).await?;
    assert_eq!(users.len(), 1);
    Ok(())
}

#[tokio::test]
async fn test_querybuilder_filter_exclude() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;

    let alice = ActiveModel {
        username: Set("alice".to_string()),
        age: Set(25),
        ..Default::default()
    };
    let bob = ActiveModel {
        username: Set("bob".to_string()),
        age: Set(30),
        ..Default::default()
    };
    alice.insert(&db).await?;
    bob.insert(&db).await?;

    let adults = RuniqueQueryBuilder::new(Entity::find())
        .filter(Column::Age.gte(26))
        .all(&db)
        .await?;
    assert_eq!(adults.len(), 1);
    assert_eq!(adults[0].username, "bob");

    let not_bob = RuniqueQueryBuilder::new(Entity::find())
        .exclude(Column::Username.eq("bob"))
        .all(&db)
        .await?;
    assert_eq!(not_bob.len(), 1);
    assert_eq!(not_bob[0].username, "alice");

    Ok(())
}

#[tokio::test]
async fn test_querybuilder_applies_admin_gate_scope() -> Result<(), DbErr> {
    use crate::auth::gate::{GateCtx, decision::check::authorize_list, test_support::fixtures};

    let db = fixtures::db().await;
    let user = fixtures::staff(
        fixtures::pk(10),
        "notes",
        [false, false, true, false, false, false, false],
    );
    let proof = authorize_list::<fixtures::note::Entity>(&GateCtx {
        db: &db,
        user: &user,
    })
    .unwrap();

    for id in [4, 5] {
        fixtures::note::ActiveModel {
            id: Set(id),
            owner_id: Set(Some(fixtures::pk(10))),
        }
        .insert(&db)
        .await?;
    }

    let descending = search!(fixtures::note::Entity => desc Id)
        .filter_by_gate(&proof)
        .all(&db)
        .await?;
    let descending_ids = descending.iter().map(|note| note.id).collect::<Vec<_>>();
    assert_eq!(descending_ids, [5, 4, 1]);

    let ascending = search!(fixtures::note::Entity)
        .filter_by_gate(&proof)
        .order_by_asc(fixtures::note::Column::Id)
        .all(&db)
        .await?;
    let ascending_ids = ascending.iter().map(|note| note.id).collect::<Vec<_>>();
    assert_eq!(ascending_ids, [1, 4, 5]);
    Ok(())
}

#[tokio::test]
async fn test_querybuilder_order_limit_count_first() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;

    for i in 1..=3 {
        let user = ActiveModel {
            username: Set(format!("user{}", i)),
            age: Set(20 + i),
            ..Default::default()
        };
        user.insert(&db).await?;
    }

    let count = RuniqueQueryBuilder::new(Entity::find()).count(&db).await?;
    assert_eq!(count, 3);

    let first = RuniqueQueryBuilder::new(Entity::find())
        .order_by_asc(Column::Age)
        .first(&db)
        .await?
        .unwrap();
    assert_eq!(first.age, 21);

    let limited = RuniqueQueryBuilder::new(Entity::find())
        .limit(2)
        .all(&db)
        .await?;
    assert_eq!(limited.len(), 2);

    Ok(())
}

#[tokio::test]
async fn test_querybuilder_filter_many() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;
    for (name, age) in [("alice", 25), ("bob", 30), ("carol", 25)] {
        ActiveModel {
            username: Set(name.to_string()),
            age: Set(age),
            ..Default::default()
        }
        .insert(&db)
        .await?;
    }
    let result = RuniqueQueryBuilder::new(Entity::find())
        .filter_many([(Column::Age, 25)])
        .all(&db)
        .await?;
    assert_eq!(result.len(), 2);
    Ok(())
}

#[tokio::test]
async fn test_querybuilder_exclude_many() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;
    for (name, age) in [("alice", 25), ("bob", 30)] {
        ActiveModel {
            username: Set(name.to_string()),
            age: Set(age),
            ..Default::default()
        }
        .insert(&db)
        .await?;
    }
    let result = RuniqueQueryBuilder::new(Entity::find())
        .exclude_many([(Column::Username, "bob".to_string())])
        .all(&db)
        .await?;
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].username, "alice");
    Ok(())
}

#[tokio::test]
async fn test_querybuilder_order_by_desc() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;
    for i in 1..=3 {
        ActiveModel {
            username: Set(format!("u{}", i)),
            age: Set(20 + i),
            ..Default::default()
        }
        .insert(&db)
        .await?;
    }
    let result = RuniqueQueryBuilder::new(Entity::find())
        .order_by_desc(Column::Age)
        .first(&db)
        .await?
        .unwrap();
    assert_eq!(result.age, 23);
    Ok(())
}

#[tokio::test]
async fn test_querybuilder_desc_asc_aliases() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;
    for i in 1..=3 {
        ActiveModel {
            username: Set(format!("u{}", i)),
            age: Set(20 + i),
            ..Default::default()
        }
        .insert(&db)
        .await?;
    }
    let asc_first = RuniqueQueryBuilder::new(Entity::find())
        .asc(Column::Age)
        .first(&db)
        .await?
        .unwrap();
    assert_eq!(asc_first.age, 21);

    let desc_first = RuniqueQueryBuilder::new(Entity::find())
        .desc(Column::Age)
        .first(&db)
        .await?
        .unwrap();
    assert_eq!(desc_first.age, 23);
    Ok(())
}

#[tokio::test]
async fn test_querybuilder_offset() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;
    for i in 1..=4 {
        ActiveModel {
            username: Set(format!("u{}", i)),
            age: Set(i),
            ..Default::default()
        }
        .insert(&db)
        .await?;
    }
    let result = RuniqueQueryBuilder::new(Entity::find())
        .order_by_asc(Column::Age)
        .limit(10)
        .offset(2)
        .all(&db)
        .await?;
    assert_eq!(result.len(), 2);
    assert_eq!(result[0].age, 3);
    Ok(())
}

#[tokio::test]
async fn test_querybuilder_into_select() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;
    ActiveModel {
        username: Set("alice".to_string()),
        age: Set(25),
        ..Default::default()
    }
    .insert(&db)
    .await?;
    let select = RuniqueQueryBuilder::new(Entity::find()).into_select();
    let result = select.all(&db).await?;
    assert_eq!(result.len(), 1);
    Ok(())
}
