use std::sync::Arc;

use axum::{
    Extension, Router,
    body::Body,
    extract::Request,
    http::StatusCode,
    middleware::{self, Next},
    routing::get,
};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, ConnectionTrait, Schema};
use tower::ServiceExt;
use tower_sessions::{MemoryStore, Session};

use super::{declared_route_access, fresh_user};
use crate::{
    admin::router::routes::AdminState,
    aliases::AEngine,
    auth::{
        constants::SESSION_USER_ID_KEY,
        gate::{AdminConstraint, test_support::fixtures::pk},
        permissions::rank::Rang,
        user::{self, current_user::CurrentUser},
    },
    config::RuniqueConfig,
    engine::RuniqueEngine,
    middleware::session::{AccountRead, auth_middleware},
    schema::Pk,
};

/// Two admins, to tell the right one, and a plain member.
async fn engine() -> AEngine {
    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    conn.execute(
        &Schema::new(sea_orm::DatabaseBackend::Sqlite).create_table_from_entity(user::Entity),
    )
    .await
    .unwrap();
    let now = chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    for (id, name, active, admin) in [
        (pk(1), "alice", true, true),
        (pk(2), "bob", true, true),
        (pk(3), "member", true, false),
    ] {
        user::ActiveModel {
            id: Set(id),
            username: Set(name.into()),
            email: Set(format!("{name}@example.com")),
            password: Set("x".into()),
            is_active: Set(active),
            is_dirigeant: Set(false),
            is_admin: Set(admin),
            is_superuser: Set(false),
            activated_at: Set(Some(now)),
            ..Default::default()
        }
        .insert(&conn)
        .await
        .unwrap();
    }
    Arc::new(RuniqueEngine::new(
        RuniqueConfig::default(),
        tera::Tera::default(),
        conn,
    ))
}

/// The constraint's account and the extension's, from the handler.
async fn who(req: Request) -> String {
    let carried = req.extensions().get::<AdminConstraint>().map(|c| &c.0);
    let ext = req.extensions().get::<CurrentUser>();
    match (carried, ext) {
        (Some(c), Some(e)) if c.id == e.id && c.username == e.username => {
            format!("{}:{}", c.id, c.username)
        }
        (None, None) => "none".to_string(),
        _ => "mismatch".to_string(),
    }
}

fn account(id: Pk, username: &str) -> CurrentUser {
    CurrentUser {
        id,
        username: username.into(),
        rang: Rang::Admin,
        groupes: Vec::new(),
        droits: Vec::new(),
    }
}

/// The auth middleware's reading serves the admin too: no second lookup.
/// An account that isn't the session's is never taken.
#[tokio::test]
async fn the_account_already_read_for_the_request_is_not_read_again() {
    let engine = engine().await;
    let session = Session::new(None, Arc::new(MemoryStore::default()), None);
    let name = |user: Option<CurrentUser>| user.map(|u| u.username);

    let read = AccountRead(account(pk(9), "not in the table"));
    let user = fresh_user(&engine, &session, pk(9), Some(read)).await;
    assert_eq!(name(user.unwrap()).as_deref(), Some("not in the table"));

    let read = AccountRead(account(pk(9), "someone else"));
    let user = fresh_user(&engine, &session, pk(1), Some(read)).await;
    assert_eq!(name(user.unwrap()).as_deref(), Some("alice"));

    let user = fresh_user(&engine, &session, pk(9), None).await;
    assert_eq!(name(user.unwrap()), None);
}

#[tokio::test]
async fn the_auth_middleware_hands_over_the_account_it_read() {
    let engine = engine().await;
    let session = Session::new(None, Arc::new(MemoryStore::default()), None);
    session.insert(SESSION_USER_ID_KEY, pk(2)).await.unwrap();
    let read = |req: Request| async move {
        let read = req.extensions().get::<AccountRead>();
        read.map_or("none".to_string(), |read| read.0.username.clone())
    };
    let app = Router::new()
        .route("/page", get(read))
        .layer(middleware::from_fn(auth_middleware));
    let mut req = Request::builder().uri("/page").body(Body::empty()).unwrap();
    req.extensions_mut().insert(engine);
    req.extensions_mut().insert(session);
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(crate::test_support::response_text(resp).await, "bob");
}

async fn call(engine: AEngine, signed_in: Option<Pk>) -> (StatusCode, String) {
    let session = Session::new(None, Arc::new(MemoryStore::default()), None);
    if let Some(id) = signed_in {
        session.insert(SESSION_USER_ID_KEY, id).await.unwrap();
    }
    let config = crate::admin::config::AdminConfig::new();
    let state = Extension(Arc::new(AdminState {
        paths: crate::admin::router::AdminPaths::new(&config.prefix),
        sheets: Default::default(),
        config: Arc::new(config),
        login_guard: None,
    }));
    let app = Router::new()
        .route("/page", get(who))
        .layer(middleware::from_fn(declared_route_access))
        .layer(state)
        .layer(middleware::from_fn(move |mut req: Request, next: Next| {
            let engine = engine.clone();
            let session = session.clone();
            async move {
                req.extensions_mut().insert(engine);
                req.extensions_mut().insert(session);
                next.run(req).await
            }
        }));
    let resp = app
        .oneshot(Request::builder().uri("/page").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    (status, crate::test_support::response_text(resp).await)
}

#[tokio::test]
async fn the_constraint_carries_the_account_read_from_the_session() {
    let engine = engine().await;
    let (status, body) = call(engine.clone(), Some(pk(1))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, format!("{}:alice", pk(1)));
    let (status, body) = call(engine, Some(pk(2))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, format!("{}:bob", pk(2)));
}

#[tokio::test]
async fn a_refused_account_gets_no_constraint_and_no_handler() {
    let engine = engine().await;
    for (label, signed_in) in [
        ("member", Some(pk(3))),
        ("unknown id", Some(pk(9))),
        ("anonymous", None),
    ] {
        let (status, body) = call(engine.clone(), signed_in).await;
        assert_eq!(status, StatusCode::SEE_OTHER, "{label}");
        assert_eq!(body, "", "{label}");
    }
}

/// The database not answering says nothing about the account: neither the
/// handler nor a redirect, and the session is left alone.
#[tokio::test]
async fn an_account_that_cannot_be_read_gets_a_503_and_no_handler() {
    let engine = engine().await;
    let (status, _) = call(engine.clone(), Some(pk(1))).await;
    assert_eq!(status, StatusCode::OK, "readable: served");

    engine
        .db
        .execute_unprepared("DROP TABLE eihwaz_users")
        .await
        .unwrap();
    let (status, body) = call(engine, Some(pk(1))).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body, "");
}

/// Checked here too: a session the auth middleware couldn't close still
/// holds its `user_id`, and must not reach an admin route.
#[tokio::test]
async fn an_outdated_session_gets_no_constraint_and_no_handler() {
    let engine = engine().await;
    crate::auth::BuiltinUserEntity::increase_session_version(&engine.db, pk(1))
        .await
        .unwrap();

    let (status, body) = call(engine.clone(), Some(pk(1))).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(body, "");

    let (status, body) = call(engine, Some(pk(2))).await;
    assert_eq!(status, StatusCode::OK, "another account is left alone");
    assert_eq!(body, format!("{}:bob", pk(2)));
}
