use sea_orm::{ConnectionTrait, Schema};

use super::*;
use chrono::NaiveDateTime;

use crate::{auth::gate::test_support::fixtures::pk, security::password::hash};

const OLD: &str = "old-password";
const NEW: &str = "new-password";

fn long_ago() -> NaiveDateTime {
    chrono::NaiveDate::from_ymd_opt(2000, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
}

/// An account whose hash is a bcrypt one: outdated under the default
/// configuration (`Auto` with Argon2), so a sign-in rewrites it.
async fn account_under_bcrypt() -> ADb {
    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    conn.execute(&schema.create_table_from_entity(Entity))
        .await
        .unwrap();
    ActiveModel {
        id: Set(pk(7)),
        username: Set("alice".into()),
        email: Set("alice@example.com".into()),
        password: Set(bcrypt::hash(OLD, 4).unwrap()),
        is_active: Set(true),
        is_dirigeant: Set(false),
        is_admin: Set(false),
        is_superuser: Set(false),
        activated_at: Set(Some(Utc::now().naive_utc())),
        updated_at: Set(Some(long_ago())),
        ..Default::default()
    }
    .insert(&conn)
    .await
    .unwrap();
    ADb::from_connection(conn)
}

async fn stored(db: &ADb) -> String {
    Entity::find_by_id(pk(7))
        .one(db)
        .await
        .unwrap()
        .unwrap()
        .password
}

async fn updated_at(db: &ADb) -> Option<NaiveDateTime> {
    Entity::find_by_id(pk(7))
        .one(db)
        .await
        .unwrap()
        .unwrap()
        .updated_at
}

// The sign-in read the account, then the password was changed (a reset)
// before its rehash wrote: the change must stay.
#[tokio::test]
async fn a_password_changed_during_the_sign_in_is_not_overwritten_by_its_rehash() {
    let db = account_under_bcrypt().await;
    let read_by_the_sign_in = Entity::find_by_id(pk(7)).one(&db).await.unwrap().unwrap();
    BuiltinUserEntity::update_password_by_id(&db, pk(7), &hash(NEW).unwrap())
        .await
        .unwrap();
    let changed_at = updated_at(&db).await;

    let old_hash = read_by_the_sign_in.password.clone();
    let returned = rehash_if_outdated(&db, read_by_the_sign_in, OLD).await;

    let stored = stored(&db).await;
    assert_eq!(returned.password, old_hash, "no rewrite, none claimed");
    assert!(verify(NEW, &stored), "the change made meanwhile stays");
    assert!(!verify(OLD, &stored), "the old password doesn't come back");
    assert_eq!(updated_at(&db).await, changed_at, "nothing written");
}

#[tokio::test]
async fn an_outdated_hash_left_alone_meanwhile_is_rewritten() {
    let db = account_under_bcrypt().await;
    let read_by_the_sign_in = Entity::find_by_id(pk(7)).one(&db).await.unwrap().unwrap();
    assert_eq!(updated_at(&db).await, Some(long_ago()), "dated long ago");

    let signed_in = rehash_if_outdated(&db, read_by_the_sign_in, OLD).await;

    let stored = stored(&db).await;
    assert!(stored.starts_with("$argon2id$"), "{stored}");
    assert_eq!(signed_in.password, stored);
    assert!(verify(OLD, &stored));
    assert!(
        updated_at(&db).await.is_some_and(|at| at > long_ago()),
        "the rewrite dates the account"
    );
}

#[tokio::test]
async fn a_sign_in_rewrites_an_outdated_hash_only_with_the_right_password() {
    let db = account_under_bcrypt().await;
    let before = stored(&db).await;

    assert!(authenticate_user(&db, "alice", NEW).await.is_none());
    assert_eq!(
        stored(&db).await,
        before,
        "a wrong password rewrites nothing"
    );

    let user = authenticate_user(&db, "alice", OLD).await.unwrap();
    let stored = stored(&db).await;
    assert!(stored.starts_with("$argon2id$"), "{stored}");
    assert_eq!(user.password, stored);
    assert!(verify(OLD, &stored));
}
