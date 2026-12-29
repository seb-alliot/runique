use sea_orm::{ActiveModelTrait, Set, entity::prelude::*};

use super::*;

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

// Objects implementation for our test Entity
impl Entity {
    #[allow(non_upper_case_globals)]
    pub const objects: Objects<Self> = Objects::new();
}

#[tokio::test]
async fn test_objects_all() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;

    let user = ActiveModel {
        username: Set("alice".to_string()),
        age: Set(25),
        ..Default::default()
    };
    user.insert(&db).await?;

    let users = Entity::objects.all().all(&db).await?;
    assert_eq!(users.len(), 1);
    Ok(())
}

#[tokio::test]
async fn test_objects_filter() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;

    let young = ActiveModel {
        username: Set("young".to_string()),
        age: Set(16),
        ..Default::default()
    };
    let adult = ActiveModel {
        username: Set("adult".to_string()),
        age: Set(25),
        ..Default::default()
    };
    young.insert(&db).await?;
    adult.insert(&db).await?;

    let adults = Entity::objects.filter(Column::Age.gte(18)).all(&db).await?;
    assert_eq!(adults.len(), 1);
    assert_eq!(adults[0].username, "adult");
    Ok(())
}

#[tokio::test]
async fn test_objects_exclude() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;

    let alice = ActiveModel {
        username: Set("alice".to_string()),
        age: Set(25),
        ..Default::default()
    };
    let banned = ActiveModel {
        username: Set("banned".to_string()),
        age: Set(30),
        ..Default::default()
    };
    alice.insert(&db).await?;
    banned.insert(&db).await?;

    let active_users = Entity::objects.exclude(Column::Age.eq(30)).all(&db).await?;
    assert_eq!(active_users.len(), 1);
    assert_eq!(active_users[0].username, "alice");
    Ok(())
}

#[tokio::test]
async fn test_objects_count() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;

    for i in 1..=3 {
        let user = ActiveModel {
            username: Set(format!("user{}", i)),
            age: Set(20 + i),
            ..Default::default()
        };
        user.insert(&db).await?;
    }

    let count = Entity::objects.count(&db).await?;
    assert_eq!(count, 3);
    Ok(())
}

#[tokio::test]
async fn test_objects_get_found() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;
    let inserted = ActiveModel {
        username: Set("diana".to_string()),
        age: Set(28),
        ..Default::default()
    }
    .insert(&db)
    .await?;

    let user = Entity::objects.get(&db, inserted.id).await?;
    assert_eq!(user.username, "diana");
    Ok(())
}

#[tokio::test]
async fn test_objects_get_not_found() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;
    let result = Entity::objects.get(&db, 9999).await;
    assert!(result.is_err());
    Ok(())
}

#[tokio::test]
async fn test_objects_get_optional_found() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;
    let inserted = ActiveModel {
        username: Set("eve".to_string()),
        age: Set(22),
        ..Default::default()
    }
    .insert(&db)
    .await?;

    let result = Entity::objects.get_optional(&db, inserted.id).await?;
    assert!(result.is_some());
    assert_eq!(result.unwrap().username, "eve");
    Ok(())
}

#[tokio::test]
async fn test_objects_get_optional_not_found() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;
    let result = Entity::objects.get_optional(&db, 9999).await?;
    assert!(result.is_none());
    Ok(())
}

#[tokio::test]
async fn test_objects_filter_many() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;
    for (name, age) in [("a", 20), ("b", 25), ("c", 20)] {
        ActiveModel {
            username: Set(name.to_string()),
            age: Set(age),
            ..Default::default()
        }
        .insert(&db)
        .await?;
    }
    let result = Entity::objects
        .filter_many([(Column::Age, 20)])
        .all(&db)
        .await?;
    assert_eq!(result.len(), 2);
    Ok(())
}

#[tokio::test]
async fn test_objects_exclude_many() -> Result<(), DbErr> {
    let db = crate::test_support::sqlite_with(Entity).await?;
    for (name, age) in [("x", 10), ("y", 20)] {
        ActiveModel {
            username: Set(name.to_string()),
            age: Set(age),
            ..Default::default()
        }
        .insert(&db)
        .await?;
    }
    let result = Entity::objects
        .exclude_many([(Column::Username, "x".to_string())])
        .all(&db)
        .await?;
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].username, "y");
    Ok(())
}
