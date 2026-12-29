use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request},
    middleware::{self, Next},
    routing::get,
};
use serial_test::serial;
use tower::ServiceExt;
use tower_sessions::Session;

use super::MiddlewareStaging;
use crate::{config::RuniqueConfig, engine::RuniqueEngine, security::csrf::CsrfToken};

/// Writes `mark` in the `x-order` header of the request on its way in.
fn marks(mark: &'static str) -> impl FnOnce(Router) -> Router + Send + 'static {
    move |router| {
        router.layer(middleware::from_fn(
            move |mut request: Request<Body>, next: Next| async move {
                let headers = request.headers_mut();
                let so_far = headers
                    .get("x-order")
                    .map_or("", |v| v.to_str().unwrap())
                    .to_string();
                headers.insert("x-order", format!("{so_far}{mark}").parse().unwrap());
                next.run(request).await
            },
        ))
    }
}

#[tokio::test]
#[serial]
async fn many_custom_middlewares_run_in_the_order_they_were_added() {
    let config = RuniqueConfig::default();
    let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let mut engine = RuniqueEngine::new(config, tera::Tera::default(), db);
    let mut staging = MiddlewareStaging::new(engine.config.server.clone());
    engine.sessions = staging.session_stores(&engine.config.server.session, None);
    for mark in ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"] {
        staging = staging.add_custom(marks(mark));
    }
    staging = staging
        .add_custom_after_session(marks("1"))
        .add_custom_after_session(marks("2"));
    let shown =
        |headers: HeaderMap| async move { headers["x-order"].to_str().unwrap().to_string() };
    let app = staging
        .apply_middleware(Router::new().route("/", get(shown)), Arc::new(engine))
        .unwrap();

    let answer = app
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let body = axum::body::to_bytes(answer.into_body(), 100).await.unwrap();
    assert_eq!(body, "abcdefghijkl12");
}

#[tokio::test]
#[serial]
async fn only_a_middleware_after_the_session_can_read_it() {
    fn told(name: &'static str) -> impl FnOnce(Router) -> Router + Send + 'static {
        move |router| {
            router.layer(middleware::from_fn(
                move |mut request: Request<Body>, next: Next| async move {
                    let known = request.extensions().get::<Session>().is_some()
                        && request.extensions().get::<CsrfToken>().is_some();
                    request
                        .headers_mut()
                        .insert(name, known.to_string().parse().unwrap());
                    next.run(request).await
                },
            ))
        }
    }
    let config = RuniqueConfig::default();
    let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let mut engine = RuniqueEngine::new(config, tera::Tera::default(), db);
    let mut staging = MiddlewareStaging::new(engine.config.server.clone());
    engine.sessions = staging.session_stores(&engine.config.server.session, None);
    staging = staging
        .add_custom(told("x-early"))
        .add_custom_after_session(told("x-late"));
    let shown = |headers: HeaderMap| async move {
        format!(
            "{} {}",
            headers["x-early"].to_str().unwrap(),
            headers["x-late"].to_str().unwrap()
        )
    };
    let app = staging
        .apply_middleware(Router::new().route("/", get(shown)), Arc::new(engine))
        .unwrap();

    let answer = app
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let body = axum::body::to_bytes(answer.into_body(), 100).await.unwrap();
    assert_eq!(body, "false true");
}
