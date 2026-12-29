use axum::{
    Router,
    body::Body,
    extract::DefaultBodyLimit,
    http::{Request, header},
    response::{IntoResponse, Response},
    routing::post,
};
use tower::ServiceExt;

use super::*;
use crate::errors::FrameworkTooLarge;

async fn read_all(mut multipart: Multipart) -> Response {
    loop {
        match multipart.next_field().await {
            Ok(Some(mut field)) => {
                while let Some(chunk) = field.next().await {
                    if let Err(error) = chunk {
                        return multipart_error(error).into_response();
                    }
                }
            }
            Ok(None) => return StatusCode::OK.into_response(),
            Err(error) => return multipart_error(error).into_response(),
        }
    }
}

async fn send(request: Request<Body>, limit: usize) -> Response {
    Router::new()
        .route("/upload", post(read_all))
        .layer(DefaultBodyLimit::max(limit))
        .oneshot(request)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_body_over_the_limit_is_the_framework_413() {
    let big = "a".repeat(2000);
    let response = send(
        crate::test_support::multipart_request(&[("bio", None, big.as_str())]),
        500,
    )
    .await;
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert!(
        response.extensions().get::<FrameworkTooLarge>().is_some(),
        "the framework's 413, not a bare status"
    );
    assert_eq!(
        crate::test_support::response_text(response).await,
        t(runique_i18n::keys::framework::forms::error::BODY_TOO_LARGE)
    );
}

#[tokio::test]
async fn the_same_body_under_the_limit_is_read() {
    let big = "a".repeat(2000);
    let response = send(
        crate::test_support::multipart_request(&[("bio", None, big.as_str())]),
        100_000,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_malformed_body_is_a_stream_error_not_a_413() {
    let boundary = "b";
    let body = format!("--{boundary}\r\nthis is not a header\r\n\r\nx\r\n--{boundary}--\r\n");
    let request = Request::builder()
        .method("POST")
        .uri("/upload")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))
        .unwrap();
    let response = send(request, 100_000).await;
    assert_ne!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert!(!response.status().is_success());
    assert!(response.extensions().get::<FrameworkTooLarge>().is_none());
    assert_eq!(
        crate::test_support::response_text(response).await,
        t(runique_i18n::keys::framework::forms::error::MULTIPART_STREAM)
    );
}
