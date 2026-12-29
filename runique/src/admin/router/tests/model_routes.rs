use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::refonte_router;
use crate::admin::builder::site::AdminSite;

async fn status_of(path: &str) -> StatusCode {
    refonte_router(
        &super::AdminPaths::new("/admin"),
        std::sync::Arc::new(AdminSite::default()),
    )
    .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
    .await
    .unwrap()
    .status()
}

/// Without the layers `build_admin_router` adds, a mounted route fails on
/// its missing extensions: anything but a 404 proves the route exists.
#[tokio::test]
async fn the_list_and_detail_routes_are_mounted() {
    for path in ["/admin/notes/list", "/admin/notes/1/detail"] {
        assert_ne!(status_of(path).await, StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn a_path_outside_the_routes_is_not_found() {
    assert_eq!(status_of("/admin/notes").await, StatusCode::NOT_FOUND);
    assert_eq!(status_of("/admin/notes/1").await, StatusCode::NOT_FOUND);
    assert_eq!(status_of("/other/notes/list").await, StatusCode::NOT_FOUND);
}
