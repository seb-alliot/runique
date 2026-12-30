use std::sync::Arc;

use axum::http::Method;
use sea_orm::{ActiveModelTrait, ConnectionTrait, Schema, Set};
use tower_sessions::{MemoryStore, Session};

use super::Request;
use crate::{
    auth::{
        gate::test_support::fixtures::{as_rank, pk},
        permissions::{group, group_rights, rank::Rank, user_groups},
        user,
    },
    config::RuniqueConfig,
    engine::RuniqueEngine,
    security::csrf::CsrfToken,
};

/// A request on a database where the admin `pk(1)` holds one right of its
/// own, reading `plats`, and no one else holds any.
async fn request() -> Request {
    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    conn.execute(&schema.create_table_from_entity(user::Entity))
        .await
        .unwrap();
    conn.execute(&schema.create_table_from_entity(group::Entity))
        .await
        .unwrap();
    conn.execute(&schema.create_table_from_entity(user_groups::Entity))
        .await
        .unwrap();
    conn.execute(&schema.create_table_from_entity(group_rights::Entity))
        .await
        .unwrap();
    for n in [1, 2] {
        user::ActiveModel {
            id: Set(pk(n)),
            username: Set(format!("account{n}")),
            email: Set(format!("account{n}@example.com")),
            password: Set("x".into()),
            is_active: Set(true),
            is_director: Set(false),
            is_admin: Set(true),
            is_superuser: Set(false),
            ..Default::default()
        }
        .insert(&conn)
        .await
        .unwrap();
    }
    group_rights::ActiveModel {
        user_id: Set(Some(pk(1))),
        resource_key: Set("plats".into()),
        column_name: Set(String::new()),
        can_create: Set(false),
        can_read: Set(true),
        can_read_own: Set(false),
        can_update: Set(false),
        can_update_own: Set(false),
        can_delete: Set(false),
        can_delete_own: Set(false),
        ..Default::default()
    }
    .insert(&conn)
    .await
    .unwrap();
    let engine = Arc::new(RuniqueEngine::new(
        RuniqueConfig::default(),
        tera::Tera::default(),
        conn,
    ));
    Request::new(
        engine,
        Session::new(None, Arc::new(MemoryStore::default()), None),
        CsrfToken("ab".repeat(32)),
        Method::GET,
    )
}

#[tokio::test]
async fn the_rights_reach_the_user_and_the_template() {
    let mut req = request().await;
    req.user = Some(as_rank(1, Rank::Admin));
    req.load_user_rights().await;

    let user = req.user.as_ref().expect("still signed in");
    assert_eq!(user.rights.len(), 1);
    assert_eq!(user.rights[0].resource_key, "plats");
    assert!(user.rights[0].crud.can_read);
    assert!(!user.rights[0].crud.can_update);

    let shown = req.context.get("current_user").expect("in the template");
    assert_eq!(
        shown
            .get_from_path("rights.0.resource_key")
            .and_then(|v| v.as_str()),
        Some("plats")
    );
    assert_eq!(
        shown
            .get_from_path("rights.0.can_read")
            .and_then(|v| v.as_bool()),
        Some(true)
    );
}

#[tokio::test]
async fn an_account_only_gets_its_own_rights() {
    let mut req = request().await;
    req.user = Some(as_rank(2, Rank::Admin));
    req.load_user_rights().await;

    let user = req.user.as_ref().expect("still signed in");
    assert!(user.rights.is_empty());
    assert!(user.groups.is_empty());
}

#[tokio::test]
async fn without_a_user_nothing_is_loaded() {
    let mut req = request().await;
    req.load_user_rights().await;

    assert!(req.user.is_none());
    assert!(req.context.get("current_user").is_none());
}
